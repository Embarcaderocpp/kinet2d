use kinet2d::{Collider, ContactStats, Vec2, World};
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

struct CountAlloc;
static CALLS: AtomicU64 = AtomicU64::new(0);

#[global_allocator]
static ALLOC: CountAlloc = CountAlloc;

// SAFETY: все операции делегируются System с исходными указателями и Layout.
// Счётчик атомарный, обработчики аллокатора сами память не выделяют.
unsafe impl GlobalAlloc for CountAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, size: usize) -> *mut u8 {
        CALLS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.realloc(ptr, layout, size) }
    }
}

fn verify_allocations() {
    let mut world = World::with_capacity(128, 128).unwrap();
    let square = Collider::new(Vec2::from_units(1, 1)).unwrap();
    let before = CALLS.load(Ordering::Relaxed);
    for _ in 0..4 {
        for _ in 0..128 {
            let id = world.spawn(Vec2::ZERO, Vec2::from_raw(1, 0), ()).unwrap();
            world.set_collider(id, square).unwrap();
        }
        world.step();
        assert_eq!(
            world
                .visit_contacts(|c, _, _| {
                    black_box(c);
                })
                .contacts,
            8128
        );
        loop {
            let next = world.bodies().next().map(|b| b.entity);
            let Some(id) = next else { break };
            world.remove_collider(id).unwrap();
            world.despawn(id).unwrap();
        }
    }
    let allocations = CALLS.load(Ordering::Relaxed) - before;
    assert_eq!(allocations, 0);
    println!("spawn / attach / step / contacts / detach / despawn: {allocations} allocations");
}

fn tick(world: &mut World, detect: bool) -> ContactStats {
    black_box(&mut *world).step();
    if detect {
        world.visit_contacts(|c, _, _| {
            black_box(c);
        })
    } else {
        ContactStats::default()
    }
}

fn measure(label: &str, count: usize, columns: usize, spacing: i32, detect: bool, ticks: u32) {
    let mut world = World::with_capacity(count, if detect { count } else { 0 }).unwrap();
    let square = Collider::new(Vec2::from_units(1, 1)).unwrap();
    for i in 0..count {
        let p = Vec2::from_units(
            (i % columns) as i32 * spacing,
            (i / columns) as i32 * spacing,
        );
        let id = world.spawn(p, Vec2::from_raw(1, 0), ()).unwrap();
        if detect {
            world.set_collider(id, square).unwrap();
        }
    }
    for _ in 0..12 {
        black_box(tick(&mut world, detect));
    }
    let mut samples = [0; 9];
    let mut stats = ContactStats::default();
    let before = CALLS.load(Ordering::Relaxed);
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..ticks {
            stats = black_box(tick(&mut world, detect));
        }
        *sample = start.elapsed().as_nanos() / u128::from(ticks);
    }
    let allocations = CALLS.load(Ordering::Relaxed) - before;
    assert_eq!(allocations, 0);
    samples.sort_unstable();
    println!("{label:12}  N={count:5}  C={:5}  ns/tick={:9}  bytes={:7}  candidates={:7}  contacts={:6}  alloc={allocations}",
        world.collider_count(), samples[samples.len() / 2], world.reserved_bytes(), stats.candidates, stats.contacts);
}

fn verify_map_frame() {
    use kinet2d::{
        audio::Mixer,
        events::Events,
        graphics::Camera,
        map::{Map, Tile},
    };
    let mut map = Map::new(32, 32, Camera::Top).unwrap();
    let mut frame = vec![[0; 3]; 512 * 512];
    let mut events = Events::new(4, 4).unwrap();
    let mut mixer = Mixer::<4>::default();
    let shape = Collider::new(Vec2::from_raw(100, 100)).unwrap();
    let mut pcm = [0; 512];
    let before = CALLS.load(Ordering::Relaxed);
    for y in 0..32 {
        for x in 0..32 {
            map.set(
                x,
                y,
                Tile {
                    texture: 1,
                    solid: true,
                },
            )
            .unwrap();
        }
    }
    for camera in [Camera::Top, Camera::Side, Camera::Angled] {
        events.input.send(camera).unwrap();
        map.camera = events.input.receive().unwrap();
        let (cx, cy) = camera.project(16, 16);
        map.camera
            .render(&map, (256 - cx, 256 - cy), 512, &mut frame);
        black_box(&frame);
        let hit = map
            .overlaps(Vec2::from_units(16, 16), shape)
            .next()
            .unwrap();
        events.output.send(hit).unwrap();
        black_box(events.output.receive());
        mixer.play(&[300, -300], 255, false).unwrap();
        mixer.mix(&mut pcm);
        black_box(&pcm);
    }
    let allocations = CALLS.load(Ordering::Relaxed) - before;
    assert_eq!(allocations, 0);
    println!("map / cameras / clipping / events / audio: {allocations} allocations");
}

#[cfg(feature = "services")]
fn verify_services() {
    use kinet2d::{graphics::Camera, map::Tile, services::*};
    use std::time::Duration;

    let mut scenes = SceneService::new(2).unwrap();
    for id in 0..2 {
        let maps = MapService::generate(8, 8, Camera::Top, 0, |x, _| Tile {
            texture: 1,
            solid: x == 2,
        })
        .unwrap();
        let mut world = World::with_capacity(4, 4).unwrap();
        let entity = world
            .spawn(
                Vec2::from_raw(384, 384),
                Vec2::ZERO,
                Sprite {
                    texture: 5,
                    visible: true,
                    order: 0,
                },
            )
            .unwrap();
        world
            .set_collider(entity, Collider::new(Vec2::from_raw(64, 64)).unwrap())
            .unwrap();
        scenes.create(id, Scene { world, maps }).unwrap();
    }
    let mut render = RenderService::new(4).unwrap();
    let mut frame = vec![[0; 3]; 128 * 128];
    let mut resources = ResourceService::new(1).unwrap();
    resources
        .load_with(0, || Ok::<_, ()>([255i16, -255]))
        .unwrap();
    let mut input = InputService::<1>::default();
    let mut audio = AudioService::<2>::default();
    let mut events = EventService::new(&[4]).unwrap();
    let mut time = TimeService::new(Duration::from_millis(10), 2, 1).unwrap();
    time.schedule(0, 2, true);
    let physics = PhysicsService::default();
    let mut samples = [0; 32];

    let before = CALLS.load(Ordering::Relaxed);
    for _ in 0..32 {
        input.begin_frame();
        input.apply(Input::Axis(0, 0, 256));
        time.advance(Duration::from_millis(10), |_, _| {
            scenes.switch(1 - scenes.active_id().unwrap()).unwrap();
        });
        let scene = scenes.active_mut().unwrap();
        for body in scene.world.bodies_mut() {
            body.velocity.x = i32::from(input.axis(0, 0).unwrap());
        }
        physics.step(&mut scene.world, &scene.maps, |hit| {
            events.send(0, hit).unwrap()
        });
        assert!(events.receive(0).is_some());
        audio.play(resources.get(0).unwrap(), 255).unwrap();
        audio.mix(&mut samples);
        black_box(&samples);
        render
            .render(&scene.maps, &scene.world, 128, &mut frame, |body| {
                Some(*body.data)
            })
            .unwrap();
        black_box(&frame);
    }
    let allocations = CALLS.load(Ordering::Relaxed) - before;
    assert_eq!(allocations, 0);
    println!("9 services / 32 frames: {allocations} allocations");
}

fn main() {
    #[cfg(feature = "services")]
    verify_services();
    verify_map_frame();
    verify_allocations();
    measure("motion", 10_000, 100, 4, false, 500);
    measure("grid", 4096, 64, 4, true, 12);
    measure("pile", 256, 1, 0, true, 24);
}
