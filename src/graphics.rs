//! Проекция карты, растеризация тайлов и потоковая сборка сцены.
use crate::map::{Map, Tile, BUILTINS};

/// Непрозрачная текстура 16 × 16, RGB, построчно.
pub type Texture = [[u8; 3]; 256];

/// Ракурс карты. Ось Y направлена вниз на экране.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
#[repr(u8)]
pub enum Camera {
    /// План, X вправо, Y вниз.
    Top = 0,
    /// Вертикальный срез платформера, X вправо, Y вверх.
    Side = 1,
    /// Изометрия 2:1, обе оси уходят вниз от верхнего угла.
    Angled = 2,
}

impl Camera {
    /// Центр клетки в пикселях относительно центра (0,0).
    pub fn project(self, x: u16, y: u16) -> (i32, i32) {
        let (x, y) = (i32::from(x), i32::from(y));
        match self {
            Self::Top => (16 * x, 16 * y),
            Self::Side => (16 * x, -16 * y),
            Self::Angled => (16 * (x - y), 8 * (x + y)),
        }
    }

    /// Обратная проекция пикселя на сетку. Граница относится к следующей клетке.
    pub fn pick(self, map: &Map, px: i32, py: i32) -> Option<(u16, u16)> {
        let (x, y) = (i64::from(px), i64::from(py));
        let (u, v) = match self {
            Self::Top => (2 * x, 2 * y),
            Self::Side => (2 * x, -2 * y),
            Self::Angled => (x + 2 * y, 2 * y - x),
        };
        let index = |v: i64| u16::try_from((v + 16).div_euclid(32)).ok();
        let pos = (index(u)?, index(v)?);
        map.get(pos.0, pos.1).map(|_| pos)
    }

    /// Генерирует команды в порядке рисования без создания списка и сортировки.
    /// Прозрачные клетки пропускаются. Для рамок коллизий используйте Map::get.
    pub fn scene(self, map: &Map) -> impl Iterator<Item = Draw> + '_ {
        let (w, h) = map.size();
        (0..h).flat_map(move |row| {
            let y = if self == Self::Side { h - 1 - row } else { row };
            (0..w).filter_map(move |x| {
                let tile = map.get(x, y)?;
                (tile.texture != 0).then(|| Draw {
                    cell: (x, y),
                    center: self.project(x, y),
                    tile,
                })
            })
        })
    }

    /// Рисует сцену в переданный построчный RGB-буфер. Ширина задаётся
    /// в пикселях, высота выводится из длины. Начало задаёт экранный центр
    /// клетки (0,0). Пиксели за границами обрезаются, фон задаёт вызывающий код.
    pub fn render(self, map: &Map, origin: (i32, i32), width: usize, target: &mut [[u8; 3]]) {
        if width == 0 {
            return;
        }
        let size = (width, target.len() / width);
        for cmd in self.scene(map) {
            let x = i64::from(origin.0) + i64::from(cmd.center.0);
            let y = i64::from(origin.1) + i64::from(cmd.center.1);
            self.blit(map, cmd.tile.texture, (x, y), size, target);
        }
    }

    // Габариты материала включают крону ели и нижнюю грань изометрического блока.
    pub(crate) fn in_view(
        self,
        id: u8,
        (x, y): (i64, i64),
        (width, height): (usize, usize),
    ) -> bool {
        let (radius, bottom) = if self == Self::Angled {
            (16, 13)
        } else {
            (8, 8)
        };
        let top = if id == 5 && self != Self::Top { 21 } else { 8 };
        x + radius > 0 && y + bottom > 0 && x - radius < width as i64 && y - top < height as i64
    }

    pub(crate) fn blit(
        self,
        map: &Map,
        id: u8,
        (x, y): (i64, i64),
        (width, height): (usize, usize),
        target: &mut [[u8; 3]],
    ) {
        if !self.in_view(id, (x, y), (width, height)) {
            return;
        }
        self.rasterize(map, id, |dx, dy, color| {
            let px = x + i64::from(dx);
            let py = y + i64::from(dy);
            if (0..width as i64).contains(&px) && (0..height as i64).contains(&py) {
                target[py as usize * width + px as usize] = color;
            }
        });
    }

    pub(crate) fn surface(self, mut emit: impl FnMut(i32, i32, usize)) {
        let angled = self == Self::Angled;
        let width = if angled { 16 } else { 8 };
        for x in -width..width {
            let edge = if angled { diamond_edge(x) } else { 8 };
            for y in -edge..edge {
                // Обратная проекция центра каждого пикселя на текстуру 16 × 16.
                let (u, v) = if angled {
                    ((2 * x + 4 * y + 35) / 4, (4 * y - 2 * x + 33) / 4)
                } else {
                    (x + 8, y + 8)
                };
                emit(x, y, (16 * v + u) as usize);
            }
        }
    }

    pub(crate) fn skirt(self, mut emit: impl FnMut(i32, i32, usize, u16)) {
        if self != Self::Angled {
            return;
        }
        for x in -16..16 {
            for depth in 0..5 {
                let light = match (depth, x) {
                    (4, _) => 5,
                    (_, ..0) => 10,
                    _ => 7,
                };
                emit(
                    x,
                    diamond_edge(x) + depth,
                    240 + ((x + 16) / 2) as usize,
                    light,
                );
            }
        }
    }

    /// Растеризует один материал. Координаты пикселей заданы относительно центра.
    /// Результат можно кэшировать по паре (ракурс, материал) до замены текстуры.
    pub fn rasterize(self, map: &Map, id: u8, mut pixel: impl FnMut(i32, i32, [u8; 3])) {
        let Some(texture) = map.texture(id) else {
            return;
        };
        self.surface(|x, y, index| {
            let color = texture[index];
            let rgb = if self == Self::Side && id <= BUILTINS && y >= -4 {
                match id {
                    1 | 2 | 5 | 8 => shade(SURFACES[1][index], 6),
                    _ => shade(color, 8),
                }
            } else {
                color
            };
            pixel(x, y, rgb);
        });
        self.skirt(|x, y, index, light| {
            let base = match id {
                3 => [35, 105, 154],
                4 => [183, 133, 78],
                6 => [85, 85, 102],
                7 => [117, 66, 47],
                9.. => texture[index],
                _ => [141, 82, 56],
            };
            pixel(x, y, shade(base, light));
        });
        if id == 5 || id == 6 {
            let sprite = if id == 5 { PINE } else { ROCK };
            for (row, line) in sprite.iter().rev().enumerate() {
                for (col, ch) in line.bytes().enumerate() {
                    let color = match ch {
                        b'a' => [21, 61, 60],
                        b'b' => [21, 97, 71],
                        b'c' => [34, 139, 84],
                        b'd' => [84, 180, 92],
                        b'e' => [157, 217, 96],
                        b'f' => [102, 57, 38],
                        b'g' => [195, 120, 59],
                        b'h' => [66, 69, 89],
                        b'i' => [107, 113, 128],
                        b'j' => [159, 171, 174],
                        b'k' => [211, 218, 206],
                        _ => continue,
                    };
                    let y = if self == Self::Top {
                        7 - row as i32 * 15 / sprite.len() as i32
                    } else {
                        2 - row as i32
                    };
                    pixel(col as i32 - 7, y, color);
                }
            }
        }
    }
}

fn diamond_edge(x: i32) -> i32 {
    8 - ((2 * x + 1).abs() + 1) / 4
}

fn shade(color: [u8; 3], light: u16) -> [u8; 3] {
    color.map(|c| (u16::from(c) * light / 10) as u8)
}

/// Команда рисования. Клетка указывает на логическую позицию в карте.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Draw {
    /// Индексы столбца и строки.
    pub cell: (u16, u16),
    /// Положение центра тайла до масштабирования и сдвига камеры.
    pub center: (i32, i32),
    /// Материал и коллизия.
    pub tile: Tile,
}

const PINE: &[&str] = &[
    ".......e.......",
    "......ded......",
    "......ddc......",
    ".....edddc.....",
    ".....ddccc.....",
    "....edcccbc....",
    "....dccbbbb....",
    "...dcbcaabbb...",
    ".....ddcbc.....",
    "....eddccbc....",
    "...eddccbcbb...",
    "...ddcccbbbb...",
    "..dcccbbbbaba..",
    ".dcbbaabaabbaa.",
    "....ddccbbb....",
    "...edccccbbb...",
    "..ddccbcccbbb..",
    ".ddcccbbbbbaba.",
    ".ccbcbbbaababa.",
    "bbbaabaaabaaaba",
    "..aa..fgf..aa..",
    "......fgf......",
    "......fgf......",
    ".....ffgff.....",
];
const ROCK: &[&str] = &[
    ".....kkkkk.....",
    "...kkjjjjjk....",
    "..kjjjjjjiii...",
    ".kjjjjjjiijih..",
    ".jjjjjjiiiiih..",
    "hjjjjiiiiihihh.",
    "hiijiiiiiihhhh.",
    ".hhiiiihhhhhhh.",
    "...hhhhhhhhh...",
];

const fn make_surfaces() -> [Texture; 8] {
    let colors = [
        [
            [113, 170, 70],
            [126, 184, 76],
            [147, 196, 81],
            [97, 159, 68],
        ],
        [
            [211, 155, 83],
            [222, 169, 96],
            [237, 189, 111],
            [185, 127, 72],
        ],
        [
            [42, 153, 191],
            [45, 162, 200],
            [103, 206, 222],
            [36, 142, 188],
        ],
        [
            [241, 206, 134],
            [243, 213, 147],
            [250, 225, 164],
            [222, 184, 119],
        ],
        [[86, 152, 69], [97, 162, 75], [132, 180, 74], [74, 138, 69]],
        [
            [133, 139, 150],
            [146, 150, 159],
            [170, 173, 175],
            [106, 113, 133],
        ],
        [
            [173, 104, 57],
            [203, 137, 77],
            [226, 163, 93],
            [110, 66, 47],
        ],
        [
            [108, 172, 78],
            [127, 184, 78],
            [155, 201, 87],
            [94, 157, 72],
        ],
    ];
    let mut result = [[[0; 3]; 256]; 8];
    let mut material = 0;
    while material < 8 {
        let mut i = 0;
        while i < 256 {
            let x = i % 16;
            let y = i / 16;
            let seed = (i as u32 + 79).wrapping_mul(2654435761);
            let n = (seed ^ (seed >> 13)) % 23;
            let shade = match n {
                0..=1 => 2,
                2..=3 => 3,
                4..=11 => 0,
                _ => 1,
            };
            let mut rgb = colors[material][shade];
            if material == 2 {
                rgb = colors[2][if (y == 3 && x > 1 && x < 8)
                    || (y == 11 && x > 9)
                    || (y == 12 && x < 3)
                {
                    2
                } else {
                    (y / 4) % 2
                }];
            }
            if material == 6 {
                rgb = colors[6][if y % 4 == 3 || x == 1 || x == 14 {
                    3
                } else if y % 4 == 0 {
                    2
                } else {
                    1
                }];
            }
            if material == 7 && ((x == 4 && y == 5) || (x == 11 && y == 9) || (x == 6 && y == 13)) {
                result[material][i - 1] = [255, 234, 167];
                result[material][i - 16] = [255, 251, 216];
                rgb = [244, 116, 88];
            }
            result[material][i] = rgb;
            i += 1;
        }
        material += 1;
    }
    result
}
pub(crate) static SURFACES: [Texture; 8] = make_surfaces();
