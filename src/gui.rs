//! Генератор автономного редактора. HTML включает карту и атлас пикселей,
//! полученный тем же растеризатором, что используется игрой.
use crate::{
    graphics::Camera,
    map::{Map, Tile, BUILTINS, MAX_SIZE, MAX_TEXTURE},
};
use alloc::string::String;
use core::fmt::Write;

/// Стартовый пример с островом, мостом и ручьём.
pub fn demo() -> Map {
    let rows = [
        "......4444.......",
        "....441155144....",
        "...41551111514...",
        "..4111518111114..",
        ".41181111165514..",
        ".455111621115114.",
        "4115551122118114.",
        "43344181122111114",
        "43333411112115514",
        ".4433334442115114",
        ".411433333733344.",
        ".451144333733334.",
        "..45151144244334.",
        "..4118111221144..",
        "...44111221114...",
        ".....44424444....",
        "........4........",
    ];
    let mut map = Map::new(17, 17, Camera::Angled).unwrap();
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.bytes().enumerate() {
            if c == b'.' {
                continue;
            }
            let texture = c - b'0';
            map.set(
                x as u16,
                y as u16,
                Tile {
                    texture,
                    solid: matches!(texture, 3 | 5 | 6),
                },
            )
            .unwrap();
        }
    }
    map
}

/// Создаёт самостоятельный HTML-документ. Исходная карта остаётся у вызывающего кода.
pub fn html(map: &Map) -> String {
    let mut encoded = String::new();
    map.encode(&mut encoded);
    let mut data = String::new();
    writeln!(data,"const initial={encoded:?}, maxSize={MAX_SIZE}, maxTexture={MAX_TEXTURE}, builtin={BUILTINS};").unwrap();
    data.push_str("const views=[");
    for camera in [Camera::Top, Camera::Side, Camera::Angled] {
        let (a, b) = camera.project(1, 0);
        let (c, d) = camera.project(0, 1);
        write!(data, "{{basis:[{a},{b},{c},{d}],tiles:[").unwrap();
        for id in 1..=BUILTINS {
            let mut pixels = [0u32; 32 * 40];
            camera.rasterize(map, id, |x, y, [r, g, b]| {
                pixels[((y + 24) * 32 + x + 16) as usize] = u32::from_be_bytes([r, g, b, 255]);
            });
            write!(data, "{pixels:?},").unwrap();
        }
        // Таблица выборки текстуры для изображений, добавленных прямо в браузере.
        let mut samples = [0u16; 32 * 40];
        let mut sample = |x: i32, y: i32, index: usize, light: u16| {
            samples[((y + 24) * 32 + x + 16) as usize] = (light << 8) | index as u16;
        };
        camera.surface(|x, y, index| sample(x, y, index, 10));
        camera.skirt(sample);
        write!(data, "],samples:{samples:?}}},").unwrap();
    }
    data.push_str("];");
    include_str!("editor.template.html").replace("/*DATA*/", &data)
}

mod server;
pub use server::EditorServer;
