//! Один игровой кадр с тремя тиками, препятствием и звуковым откликом.
use kinet2d::{
    graphics::Camera,
    map::Tile,
    services::{
        AudioService, Button, EventService, Input, InputService, MapService, PhysicsService,
        RenderService, ResourceService, Scene, SceneService, Sprite, TimeService,
    },
    Collider, Vec2, World,
};
use std::time::Duration;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    const SOUND: usize = 0;
    const HIT: usize = 0;
    let maps = MapService::generate(8, 4, Camera::Top, 0, |x, _| Tile {
        texture: if x == 3 { 6 } else { 1 },
        solid: x == 3,
    })?;
    let mut world = World::with_capacity(8, 8)?;
    let player = world.spawn(
        Vec2::from_raw(128, 384),
        Vec2::ZERO,
        Sprite {
            texture: 8,
            order: 1,
            visible: true,
        },
    )?;
    world.set_collider(player, Collider::new(Vec2::from_raw(64, 64))?)?;
    let mut scenes = SceneService::new(1)?;
    scenes.create(0, Scene { world, maps })?;

    let mut resources = ResourceService::new(1)?;
    resources.load_with(HIT, || Ok::<_, std::io::Error>([3000i16, 0, -3000, 0]))?;
    let mut audio = AudioService::<4>::default();
    let mut events = EventService::new(&[8])?;
    let mut input = InputService::<1>::default();
    let mut time = TimeService::new(Duration::from_millis(10), 4, 1)?;
    let physics = PhysicsService::default();
    let mut render = RenderService::new(8)?;
    render.origin = (8, 8);
    let mut frame = vec![[0; 3]; 128 * 64];
    let mut samples = [0; 8];

    // Хост передаёт состояние клавиши и длительность кадра.
    input.begin_frame();
    let right = Button::Key(b'D');
    input.apply(Input::Button(right, true));
    let scene = scenes.active_mut().unwrap();
    let batch = time.advance(Duration::from_millis(30), |_, _| {});
    for _ in 0..batch.ticks {
        if input.button(right).unwrap().down {
            scene.world.body_mut(player).unwrap().velocity.x = 256;
        }
        physics.step(&mut scene.world, &scene.maps, |_| {
            events.send(SOUND, HIT).unwrap();
        });
    }
    while let Some(id) = events.receive(SOUND) {
        audio.play(resources.get(id).unwrap(), 255);
    }
    audio.mix(&mut samples);
    let visible = render.render(&scene.maps, &scene.world, 128, &mut frame, |body| {
        Some(*body.data)
    })?;
    let x = scene.world.body(player).unwrap().position.to_units().0;
    assert_eq!((x, visible, samples[0]), (2.75, 1, 3000));
    println!(
        "Тиков {}, X = {x}, спрайтов {visible}, PCM {samples:?}",
        batch.ticks
    );
    Ok(())
}
