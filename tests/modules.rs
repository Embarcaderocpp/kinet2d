use kinet2d::{
    audio::Mixer,
    events::Events,
    graphics::Camera,
    map::{Map, MapError, Tile},
    math::Vec2,
    physics::Collider,
    resources::Resources,
};

const CAMERAS: [Camera; 3] = [Camera::Top, Camera::Side, Camera::Angled];

#[test]
fn map_roundtrip_preserves_every_layer_and_rejects_bad_input() {
    let mut map = Map::new(3, 2, Camera::Side).unwrap();
    let tile = Tile {
        texture: 32,
        solid: true,
    };
    assert_eq!(map.set(0, 0, tile), Err(MapError::Texture));
    map.set_texture(32, core::array::from_fn(|i| [i as u8, 4, 255]))
        .unwrap();
    map.set(2, 1, tile).unwrap();
    map.set(
        1,
        0,
        Tile {
            texture: 0,
            solid: true,
        },
    )
    .unwrap();
    assert_eq!(map.set(3, 0, tile), Err(MapError::Bounds));
    let mut text = String::from("discard");
    map.encode(&mut text);
    assert_eq!(text.parse::<Map>().unwrap(), map);
    for invalid in [
        "",
        "K2M1 0 2 0 0",
        "K2M1 1 1 3 0 00",
        "K2M1 1 1 0 0 09",
        "K2M1 1 1 0 0 é",
        "K2M1 1 1 0 0 0000",
        "K2M1 1 1 0 0 01 ff",
        "K2M1 1 1 0 1 9 aa 09",
        "K2M1 513 1 1 0",
        "K2M1 2 2 0 0 0102",
    ] {
        assert!(invalid.parse::<Map>().is_err(), "{invalid}");
    }
}

#[test]
fn camera_switch_reprojects_same_cells_and_preserves_collision_bounds() {
    let mut map = Map::new(4, 3, Camera::Top).unwrap();
    map.set(
        1,
        1,
        Tile {
            texture: 3,
            solid: true,
        },
    )
    .unwrap();
    map.set(
        2,
        1,
        Tile {
            texture: 0,
            solid: true,
        },
    )
    .unwrap();
    map.set(
        0,
        0,
        Tile {
            texture: 1,
            solid: false,
        },
    )
    .unwrap();
    let shape = Collider::new(Vec2::from_raw(128, 128)).unwrap();
    for cam in CAMERAS {
        map.camera = cam;
        for x in 0..4 {
            for y in 0..3 {
                let (px, py) = cam.project(x, y);
                assert_eq!(cam.pick(&map, px, py), Some((x, y)));
            }
        }
        assert_eq!(cam.pick(&map, i32::MAX, i32::MIN), None);
        assert_eq!(cam.scene(&map).count(), 2);
        assert_eq!(map.overlaps(Vec2::from_raw(128, 384), shape).count(), 0);
        assert_eq!(
            map.overlaps(Vec2::from_raw(512, 384), shape)
                .collect::<Vec<_>>(),
            [(1, 1), (2, 1)]
        );
        assert_eq!(
            map.overlaps(Vec2::from_raw(i32::MIN, i32::MAX), shape)
                .count(),
            0
        );
    }
    assert_eq!(Camera::Side.project(1, 1), (16, -16));
    assert_eq!(Camera::Top.project(1, 1), (16, 16));
    assert_eq!(Camera::Angled.project(1, 1), (0, 16));
}

#[test]
fn rasterizer_clips_safely_and_preserves_shared_edges() {
    let mut map = Map::new(3, 3, Camera::Top).unwrap();
    map.set_texture(9, [[47, 88, 17]; 256]).unwrap();
    for y in 0..3 {
        for x in 0..3 {
            map.set(
                x,
                y,
                Tile {
                    texture: 9,
                    solid: false,
                },
            )
            .unwrap();
        }
    }
    for cam in CAMERAS {
        let mut frame = [[0; 3]; 32 * 32];
        let (x, y) = cam.project(1, 1);
        cam.render(&map, (16 - x, 16 - y), 32, &mut frame);
        for y in 10..22 {
            for x in 8..24 {
                assert_eq!(frame[y * 32 + x], [47, 88, 17]);
            }
        }
        let before = frame;
        cam.render(&map, (i32::MAX, i32::MIN), 32, &mut frame);
        cam.render(&map, (0, 0), 0, &mut frame);
        assert_eq!(frame, before);
        for id in 1..=9 {
            let mut count = 0;
            cam.rasterize(&map, id, |x, y, _| {
                assert!((-16..16).contains(&x) && (-24..16).contains(&y));
                count += 1;
            });
            assert!(count >= 256);
        }
    }
}

#[test]
fn bounded_events_and_resources_preserve_values_on_overflow() {
    let mut events = Events::new(2, 1).unwrap();
    events.input.send(1).unwrap();
    events.input.send(2).unwrap();
    assert_eq!(events.input.send(3), Err(3));
    events.output.send("collision").unwrap();
    assert_eq!(events.input.receive(), Some(1));
    assert_eq!(events.input.receive(), Some(2));
    assert_eq!(events.output.receive(), Some("collision"));
    let mut assets = Resources::new(2).unwrap();
    assert_eq!(assets.insert(1, 7), Ok(None));
    assert_eq!(assets.insert(1, 8), Ok(Some(7)));
    assert_eq!(assets.insert(2, 9), Err(9));
    assert_eq!(assets.remove(1), Some(8));
    assert_eq!(assets.get(1), None);
}

#[test]
fn pcm_clips_repeats_and_releases_slots_between_buffers() {
    let mut mixer = Mixer::<2>::default();
    assert_eq!(mixer.play(&[], 255, true), None);
    let looped = mixer.play(&[25000, -25000], 255, true).unwrap();
    mixer.play(&[25000, -25000, 1], 255, false).unwrap();
    assert_eq!(mixer.play(&[5], 255, false), None);
    let mut block = [0; 3];
    mixer.mix(&mut block);
    assert_eq!(block, [i16::MAX, i16::MIN, 25001]);
    mixer.mix(&mut block);
    assert_eq!(block, [-25000, 25000, -25000]);
    mixer.stop(looped);
    mixer.play(&[255], 100, false).unwrap();
    mixer.mix(&mut block);
    assert_eq!(block, [100, 0, 0]);
}

#[cfg(feature = "gui")]
#[test]
fn editor_contains_the_rust_map_and_all_atlases() {
    let map = kinet2d::gui::demo();
    let mut text = String::new();
    map.encode(&mut text);
    let source = kinet2d::gui::html(&map);
    assert!(source.contains(&format!("{text:?}")));
    assert!(!source.contains("/*DATA*/"));
    assert_eq!(source.matches("basis:[").count(), 3);
}
