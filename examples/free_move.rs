use kinet2d::{
    graphics::Camera,
    map::Tile,
    services::{Button, Input, InputService, MapService, PhysicsService},
    Collider, Vec2, World,
};

fn velocity(input: &InputService<1>) -> Vec2 {
    let down = |key| i32::from(input.button(Button::Key(key)).unwrap().down);
    let dx = down(b'D') - down(b'A');
    let dy = down(b'S') - down(b'W');
    let speed = if dx != 0 && dy != 0 { 12 } else { 17 };
    Vec2::from_raw(dx * speed, dy * speed)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let map = MapService::generate(6, 4, Camera::Top, 0, |x, _| Tile {
        texture: if x == 3 { 6 } else { 1 },
        solid: x == 3,
    })?;
    let mut world = World::with_capacity(1, 1)?;
    let player = world.spawn(Vec2::from_raw(680, 384), Vec2::ZERO, ())?;
    world.set_collider(player, Collider::new(Vec2::from_raw(64, 64))?)?;
    let physics = PhysicsService::default();
    let mut input = InputService::<1>::default();

    // Один кадр на тик. Замените сценарий событиями окна в своей игре.
    for (tick, (right, down)) in [(true, false), (true, true), (true, true), (false, false)]
        .into_iter()
        .enumerate()
    {
        input.begin_frame();
        input.apply(Input::Button(Button::Key(b'D'), right));
        input.apply(Input::Button(Button::Key(b'S'), down));
        *world.body_mut(player).unwrap().velocity = velocity(&input);
        physics.step(&mut world, &map, |_| {});
        let pos = world.body(player).unwrap().position;
        println!("{}: {:?}", tick + 1, pos.to_units());
        let expected = [(697, 384), (704, 396), (704, 408), (704, 408)];
        let (x, y) = expected[tick];
        assert_eq!(pos, Vec2::from_raw(x, y));
    }
    Ok(())
}
