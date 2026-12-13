//! Создание карты из кода, чтение из редактора и проверка шага персонажа.
use kinet2d::{
    audio::Mixer,
    events::Events,
    graphics::Camera,
    map::{Map, MapError, Tile},
    objects::World,
    physics::Collider,
    platform::{Native, Platform},
    resources::Resources,
    Vec2,
};

fn meadow() -> Result<Map, MapError> {
    let mut map = Map::new(12, 8, Camera::Angled)?;
    map.set_texture(
        9,
        core::array::from_fn(|i| {
            if i / 16 % 4 == 0 {
                [149, 109, 84]
            } else {
                [233, 185, 128]
            }
        }),
    )?;
    for y in 0..8 {
        for x in 0..12 {
            let texture = match (x, y) {
                (1, 0) | (3, 5) | (8, 2) => 5,
                (5, 4) => 9,
                (5, _) => 3,
                (_, 4) => 2,
                _ => 1,
            };
            map.set(
                x,
                y,
                Tile {
                    texture,
                    solid: matches!(texture, 3 | 5),
                },
            )?;
        }
    }
    Ok(map)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let os = Native::default();
    let map = if let Some(path) = std::env::args().nth(1) {
        std::str::from_utf8(&os.read(&path)?)?.parse::<Map>()?
    } else {
        let map = meadow()?;
        let mut text = String::new();
        map.encode(&mut text);
        os.write("meadow.k2m", text.as_bytes())?;
        map
    };

    // Окно 640 × 360 вокруг середины карты, формат PPM P6.
    let (w, h) = map.size();
    let (cx, cy) = map.camera.project(w - 1, h - 1);
    let mut frame = vec![[22, 24, 30]; 640 * 360];
    map.camera
        .render(&map, (320 - cx / 2, 180 - cy / 2), 640, &mut frame);
    let mut image = b"P6\n640 360\n255\n".to_vec();
    image.extend_from_slice(frame.as_flattened());
    os.write("scene.ppm", &image)?;
    println!(
        "Карта {:?}, камера {:?}, изображение scene.ppm",
        map.size(),
        map.camera
    );

    let mut world = World::with_capacity(1, 1)?;
    let start = Vec2::from_raw(128, 128);
    let player = world.spawn(start, Vec2::ZERO, ())?;
    let shape = Collider::new(Vec2::from_raw(80, 80))?;
    world.set_collider(player, shape)?;

    let mut events = Events::new(8, 8)?;
    events.input.send(Vec2::from_units(1, 0)).unwrap();
    if let Some(direction) = events.input.receive() {
        *world.body_mut(player).unwrap().velocity = direction;
    }
    world.step();
    let body = world.body_mut(player).unwrap();
    if let Some(cell) = map.overlaps(*body.position, shape).next() {
        *body.position = start;
        *body.velocity = Vec2::ZERO;
        events.output.send(cell).unwrap();
    }

    let mut sounds = Resources::new(1)?;
    sounds.insert(0, [0i16, 3000, 0, -3000]).unwrap();
    let mut mixer = Mixer::<2>::default();
    if let Some(cell) = events.output.receive() {
        println!("Проход закрыт в клетке {cell:?}");
        mixer.play(sounds.get(0).unwrap(), 255, false);
    }
    let mut pcm = [0; 8];
    mixer.mix(&mut pcm);
    println!("Позиция {:?}, звук {pcm:?}", body.position.to_units());
    Ok(())
}
