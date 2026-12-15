#![cfg(feature = "services")]

use core::time::Duration;
use kinet2d::{
    graphics::Camera,
    map::{Map, Tile},
    services::*,
    Collider, Error, Vec2, World,
};

const ONE: &str = "K2M1 1 1 0 0\n81\n";

#[test]
fn scenes_keep_objects_across_switch_and_bad_load() {
    let mut scenes = SceneService::<u8>::new(2).unwrap();
    scenes.load(1, ONE, 2, 1, 0).unwrap();
    let player = scenes
        .active_mut()
        .unwrap()
        .world
        .spawn(Vec2::ZERO, Vec2::ZERO, 42)
        .unwrap();
    assert!(matches!(
        scenes.load(0, "bad", 1, 1, 0),
        Err(SceneError::Map(_))
    ));
    assert_eq!(scenes.load(1, ONE, 1, 1, 0), Err(SceneError::Slot));
    assert!(scenes.switch(0).is_err());
    assert_eq!(scenes.active_id(), Some(1));
    scenes.load(0, ONE, 1, 1, 0).unwrap();
    scenes.switch(0).unwrap();
    assert!(scenes.active().unwrap().world.is_empty());
    scenes.switch(1).unwrap();
    assert_eq!(
        *scenes.active().unwrap().world.body(player).unwrap().data,
        42
    );
    assert!(scenes.unload(1).is_some());
    assert!(scenes.active().is_none());
    scenes.switch(0).unwrap();
    assert!(scenes.unload(1).is_none());
}

#[test]
fn map_sweeps_stop_fast_bodies_and_slide_along_invisible_layers() {
    let mut maps = MapService::generate(8, 3, Camera::Angled, 1, |_, _| Tile::default()).unwrap();
    let mut wall = Map::new(8, 3, Camera::Top).unwrap();
    for x in [2, 4] {
        for y in 0..3 {
            wall.set(
                x,
                y,
                Tile {
                    texture: 0,
                    solid: true,
                },
            )
            .unwrap();
        }
    }
    let layer = maps
        .push(Layer {
            map: wall,
            visible: false,
            collidable: true,
        })
        .unwrap();
    assert!(maps
        .push(Map::new(1, 1, Camera::Side).unwrap().into())
        .is_err());
    let mut world = World::with_capacity(2, 2).unwrap();
    let shape = Collider::new(Vec2::from_raw(64, 64)).unwrap();
    let a = world
        .spawn(Vec2::from_raw(128, 128), Vec2::from_raw(i32::MAX, 256), ())
        .unwrap();
    let b = world
        .spawn(Vec2::from_units(7, 1), Vec2::from_raw(i32::MIN, 0), ())
        .unwrap();
    world.set_collider(a, shape).unwrap();
    world.set_collider(b, shape).unwrap();
    let physics = PhysicsService::default();
    let mut hits = Vec::new();
    physics.step(&mut world, &maps, |hit| hits.push(hit));
    assert_eq!(
        hits,
        [
            Collision::Tile {
                entity: a,
                layer,
                cell: (2, 0)
            },
            Collision::Tile {
                entity: b,
                layer,
                cell: (4, 0)
            }
        ]
    );
    let first = world.body(a).unwrap();
    assert_eq!(first.position, Vec2::from_raw(448, 384));
    assert_eq!(first.velocity, Vec2::from_raw(0, 256));
    assert_eq!(world.body(b).unwrap().position.x, 1344);
    assert_eq!(maps.overlaps(first.position, shape).count(), 0);
    maps.layers_mut()[layer].collidable = false;
    *world.body_mut(a).unwrap().velocity = Vec2::from_raw(896, -128);
    let stats = physics.step(&mut world, &maps, |hit| {
        assert!(matches!(hit, Collision::Bodies(_)))
    });
    assert_eq!(stats.contacts, 1);
    assert!(maps.remove(layer).is_some());
    assert!(maps.remove(0).is_none());
}

#[test]
fn vertical_motion_handles_exact_edges_and_negative_origins() {
    let maps = MapService::generate(1, 1, Camera::Side, 0, |_, _| Tile {
        texture: 1,
        solid: true,
    })
    .unwrap();
    let mut world = World::with_capacity(2, 1).unwrap();
    let id = world
        .spawn(Vec2::from_raw(100, -320), Vec2::from_raw(0, 256), ())
        .unwrap();
    world
        .set_collider(id, Collider::new(Vec2::from_raw(32, 64)).unwrap())
        .unwrap();
    let free = world.spawn(Vec2::ZERO, Vec2::from_raw(1, 1), ()).unwrap();
    let physics = PhysicsService::default();
    physics.step(&mut world, &maps, |_| panic!("touch"));
    let mut hits = 0;
    physics.step(&mut world, &maps, |_| hits += 1);
    assert_eq!(hits, 1);
    assert_eq!(world.body(id).unwrap().position.y, -64);
    assert_eq!(world.body(free).unwrap().position, Vec2::from_raw(2, 2));
    let body = world.body_mut(id).unwrap();
    body.position.y = 900;
    body.velocity.y = -2000;
    physics.step(&mut world, &maps, |_| hits += 1);
    assert_eq!(hits, 2);
    assert_eq!(world.body(id).unwrap().position.y, 320);
}

#[test]
fn render_honors_layers_camera_order_and_capacity() {
    let mut base = Map::new(2, 2, Camera::Top).unwrap();
    base.set_texture(9, [[200, 0, 0]; 256]).unwrap();
    base.set_texture(10, [[0, 200, 0]; 256]).unwrap();
    let mut maps = MapService::new(base, 1).unwrap();
    let mut overlay = Map::new(1, 1, Camera::Side).unwrap();
    overlay
        .set(
            0,
            0,
            Tile {
                texture: 1,
                solid: false,
            },
        )
        .unwrap();
    maps.push(overlay.into()).unwrap();
    let mut world = World::with_capacity(4, 0).unwrap();
    let pos = Vec2::from_raw(128, 384);
    for (texture, order, visible, position) in [
        (9, 2, true, pos),
        (10, 1, true, pos),
        (10, 3, false, pos),
        (10, 3, true, Vec2::from_units(80, 80)),
    ] {
        world
            .spawn(
                position,
                Vec2::ZERO,
                Sprite {
                    texture,
                    order,
                    visible,
                },
            )
            .unwrap();
    }
    let mut frame = [[0; 3]; 64 * 64];
    let mut small = RenderService::new(1).unwrap();
    assert_eq!(
        small.render(&maps, &world, 64, &mut frame, |b| Some(*b.data)),
        Err(Error::EntityLimit)
    );
    assert_eq!(frame, [[0; 3]; 64 * 64]);
    let mut renderer = RenderService::new(2).unwrap();
    renderer.origin = (32, 32);
    for camera in [Camera::Top, Camera::Angled, Camera::Side] {
        frame.fill([0; 3]);
        renderer.camera = Some(camera);
        assert_eq!(
            renderer.render(&maps, &world, 64, &mut frame, |b| Some(*b.data)),
            Ok(2)
        );
        let (x, y) = camera.project(0, 1);
        assert_eq!(frame[((32 + y) * 64 + 32 + x) as usize], [200, 0, 0]);
        assert_ne!(frame[32 * 64 + 32], [0; 3]);
    }
    maps.layers_mut()[1].visible = false;
    frame.fill([0; 3]);
    renderer
        .render(&maps, &world, 64, &mut frame, |_| None)
        .unwrap();
    assert_eq!(frame, [[0; 3]; 64 * 64]);
}

#[test]
fn pause_preserves_phase_and_timers_only_count_executed_ticks() {
    let ms = Duration::from_millis;
    let mut time = TimeService::new(ms(10), 5, 2).unwrap();
    assert!(!time.schedule(0, 0, true));
    assert!(time.schedule(0, 2, true));
    assert!(time.schedule(1, 4, false));
    let mut fired = Vec::new();
    time.advance(ms(7), |_, _| panic!());
    time.set_paused(true);
    assert_eq!(time.advance(ms(500), |_, _| panic!()).remainder, ms(7));
    time.set_paused(false);
    let batch = time.advance(ms(63), |tick, id| fired.push((tick, id)));
    assert_eq!((batch.dropped, time.elapsed()), (ms(20), ms(50)));
    assert_eq!(fired, [(2, 0), (4, 0), (4, 1)]);
    assert!(!time.cancel(1));
    assert!(time.cancel(0));
    time.advance(ms(50), |_, _| panic!());
}

#[test]
fn input_tracks_transitions_and_disconnects() {
    let mut input = InputService::<1>::default();
    let keys = [Button::Key(255), Button::Mouse(1), Button::Pad(0, 6)];
    for key in keys {
        input.apply(Input::Button(key, true));
        assert!(input.button(key).unwrap().pressed);
    }
    input.apply(Input::Pointer(-3, 4));
    input.apply(Input::Wheel(3));
    input.apply(Input::Axis(0, 7, 32000));
    assert_eq!(input.wheel(), 3);
    input.begin_frame();
    assert_eq!(input.pointer(), (-3, 4));
    assert_eq!(input.wheel(), 0);
    input.apply(Input::Button(keys[0], true));
    assert!(!input.button(keys[0]).unwrap().pressed);
    assert!(!input.apply(Input::Axis(1, 0, 0)));
    input.apply(Input::Disconnect(0));
    assert!(input.button(keys[2]).unwrap().released);
    assert_eq!(input.axis(0, 7), Some(0));
    input.apply(Input::FocusLost);
    assert!(input.button(keys[0]).unwrap().released);
    assert!(!input.button(keys[1]).unwrap().down);
}

#[test]
fn event_delivery_is_fifo_and_broadcast_is_atomic() {
    let mut bus = EventService::new(&[2, 1]).unwrap();
    for _ in 0..50 {
        bus.send(1, 4).unwrap();
        assert_eq!(bus.broadcast(5), Err(5));
        assert_eq!(bus.receive(0), None);
        assert_eq!(bus.receive(1), Some(4));
        bus.broadcast(6).unwrap();
        bus.send(0, 7).unwrap();
        assert_eq!(bus.receive(0), Some(6));
        assert_eq!(bus.receive(0), Some(7));
        assert_eq!(bus.receive(1), Some(6));
    }
    assert_eq!(bus.send(2, 1), Err(1));
}

#[test]
fn cache_retries_after_failure_and_music_survives_effect_exhaustion() {
    let mut cache = ResourceService::<[i16; 2]>::new(1).unwrap();
    assert_eq!(
        cache.load_with(0, || Err("missing")),
        Err(LoadError::Source("missing"))
    );
    cache.load_with(0, || Ok::<_, ()>([255, -255])).unwrap();
    cache.load_with::<()>(0, || panic!("cache miss")).unwrap();
    let mut audio = AudioService::<1>::default();
    assert!(audio.play_music(cache.get(0).unwrap(), true));
    assert!(!audio.play_music(&[], false));
    audio.music_volume = 100;
    audio.play(&[30000], 255).unwrap();
    assert!(audio.play(&[10], 255).is_none());
    let mut samples = [0; 3];
    audio.mix(&mut samples);
    assert_eq!(samples, [30100, -100, 100]);
    audio.stop_music();
    audio.mix(&mut samples);
    assert_eq!(samples, [0; 3]);
    assert!(cache.release(0));
    assert!(cache.get(0).is_none());
}
