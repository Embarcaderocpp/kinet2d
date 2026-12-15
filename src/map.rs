//! Карта, файловый формат K2M и поиск пересечений в сетке.
//! Сторона клетки равна одной единице мира, начало в углу клетки (0, 0).
use crate::{
    graphics::{Camera, Texture},
    resources::Resources,
    Collider, Vec2, SUBPIXELS,
};
use alloc::{boxed::Box, string::String, vec::Vec};
use core::{fmt, fmt::Write, str::FromStr};

/// Максимальная длина стороны карты в клетках.
pub const MAX_SIZE: u16 = 512;
/// Количество стандартных материалов.
pub const BUILTINS: u8 = 8;
/// Наибольший допустимый номер текстуры.
pub const MAX_TEXTURE: u8 = 32;

/// Клетка с независимыми слоями изображения и коллизии.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tile {
    /// 0 — прозрачная клетка, 1–8 — встроенные текстуры, 9–32 — пользовательские.
    pub texture: u8,
    /// Сплошной прямоугольник размером в одну клетку.
    pub solid: bool,
}

/// Ошибка создания, изменения или чтения карты.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapError {
    /// Размер или координаты за пределами карты.
    Bounds,
    /// Неверный номер или отсутствует текстура.
    Texture,
    /// Неверный формат K2M.
    Format,
    /// Ошибка резервирования.
    Allocation,
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Bounds => "invalid map size or coordinates",
            Self::Texture => "invalid texture reference",
            Self::Format => "invalid K2M1 data",
            Self::Allocation => "unable to reserve map storage",
        })
    }
}
impl core::error::Error for MapError {}

/// Плотная карта, включая выбранный ракурс и пользовательские текстуры.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Map {
    width: u16,
    height: u16,
    cells: Vec<Tile>,
    custom: Resources<Box<Texture>>,
    /// Ракурс при открытии и отрисовке сцены.
    pub camera: Camera,
}

impl Map {
    /// Создаёт пустую карту. Обе стороны в диапазоне 1..=512.
    pub fn new(width: u16, height: u16, camera: Camera) -> Result<Self, MapError> {
        if !(1..=MAX_SIZE).contains(&width) || !(1..=MAX_SIZE).contains(&height) {
            return Err(MapError::Bounds);
        }
        let count = usize::from(width) * usize::from(height);
        let mut cells = Vec::new();
        cells
            .try_reserve_exact(count)
            .map_err(|_| MapError::Allocation)?;
        cells.resize(count, Tile::default());
        let custom =
            Resources::new(usize::from(MAX_TEXTURE) + 1).map_err(|_| MapError::Allocation)?;
        Ok(Self {
            width,
            height,
            cells,
            custom,
            camera,
        })
    }

    /// Ширина и высота в клетках.
    pub fn size(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    /// Устанавливает пользовательскую текстуру 16 × 16 RGB по ключу 9..=32.
    pub fn set_texture(&mut self, id: u8, texture: Texture) -> Result<(), MapError> {
        if !(BUILTINS + 1..=MAX_TEXTURE).contains(&id) {
            return Err(MapError::Texture);
        }
        self.custom
            .insert(id as usize, Box::new(texture))
            .map_err(|_| MapError::Texture)?;
        Ok(())
    }

    /// Возвращает пользовательскую текстуру либо поверхность стандартного материала.
    pub fn texture(&self, id: u8) -> Option<&Texture> {
        match id {
            1..=BUILTINS => Some(&crate::graphics::SURFACES[(id - 1) as usize]),
            _ => self.custom.get(id as usize).map(Box::as_ref),
        }
    }

    fn index(&self, x: u16, y: u16) -> Option<usize> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(y as usize * self.width as usize + x as usize)
    }

    /// Чтение клетки по координатам.
    pub fn get(&self, x: u16, y: u16) -> Option<Tile> {
        Some(self.cells[self.index(x, y)?])
    }

    /// Меняет текстуру и признак коллизии одной клетки.
    pub fn set(&mut self, x: u16, y: u16, tile: Tile) -> Result<(), MapError> {
        let i = self.index(x, y).ok_or(MapError::Bounds)?;
        if tile.texture != 0 && self.texture(tile.texture).is_none() {
            return Err(MapError::Texture);
        }
        self.cells[i] = tile;
        Ok(())
    }

    /// Строгие пересечения AABB со сплошными клетками, независимо от камеры.
    /// Возвращает индексы клеток. Пустое пространство за краями проходимо.
    pub fn overlaps(&self, center: Vec2, body: Collider) -> impl Iterator<Item = (u16, u16)> + '_ {
        let half = body.half_size();
        let (x, y) = (i64::from(center.x), i64::from(center.y));
        let (dx, dy) = (i64::from(half.x), i64::from(half.y));
        self.solid_rect(x - dx, x + dx, y - dy, y + dy)
    }

    // Полуоткрытая область в субпикселях. Широкая арифметика нужна на границах i32.
    pub(crate) fn solid_rect(
        &self,
        left: i64,
        right: i64,
        top: i64,
        bottom: i64,
    ) -> impl Iterator<Item = (u16, u16)> + '_ {
        let range = |lo: i64, hi: i64, limit: u16| {
            let unit = i64::from(SUBPIXELS);
            let clip = |v: i64| v.clamp(0, i64::from(limit)) as u16;
            clip(lo.div_euclid(unit))..clip((hi + unit - 1).div_euclid(unit))
        };
        let xs = range(left, right, self.width);
        range(top, bottom, self.height)
            .flat_map(move |y| xs.clone().map(move |x| (x, y)))
            .filter(|&(x, y)| self.get(x, y).is_some_and(|t| t.solid))
    }

    /// Записывает K2M1 в текстовый буфер. Можно повторно использовать тот же String.
    pub fn encode(&self, out: &mut String) {
        out.clear();
        writeln!(
            out,
            "K2M1 {} {} {} {}",
            self.width,
            self.height,
            self.camera as u8,
            self.custom.iter().count()
        )
        .unwrap();
        for (id, texture) in self.custom.iter() {
            write!(out, "{id} ").unwrap();
            for rgb in texture.iter().flatten() {
                write!(out, "{rgb:02x}").unwrap();
            }
            out.push('\n');
        }
        for row in self.cells.chunks(self.width as usize) {
            for tile in row {
                write!(out, "{:02x}", tile.texture | (u8::from(tile.solid) << 7)).unwrap();
            }
            out.push('\n');
        }
    }
}

fn hex<const N: usize>(s: &str) -> Result<[u8; N], MapError> {
    if !s.is_ascii() || s.len() != 2 * N {
        return Err(MapError::Format);
    }
    let mut bytes = [0; N];
    for (i, b) in bytes.iter_mut().enumerate() {
        let pair = &s[i * 2..i * 2 + 2];
        if !pair.bytes().all(|c| c.is_ascii_hexdigit()) {
            return Err(MapError::Format);
        }
        *b = u8::from_str_radix(pair, 16).map_err(|_| MapError::Format)?;
    }
    Ok(bytes)
}

impl FromStr for Map {
    type Err = MapError;
    fn from_str(s: &str) -> Result<Self, MapError> {
        let mut parts = s.split_ascii_whitespace();
        let mut next = || parts.next().ok_or(MapError::Format);
        let number = |s: &str| s.parse::<u16>().map_err(|_| MapError::Format);
        if next()? != "K2M1" {
            return Err(MapError::Format);
        }
        let w = number(next()?)?;
        let h = number(next()?)?;
        let camera = match next()? {
            "0" => Camera::Top,
            "1" => Camera::Side,
            "2" => Camera::Angled,
            _ => return Err(MapError::Format),
        };
        let count = number(next()?)?;
        if count > u16::from(MAX_TEXTURE - BUILTINS) {
            return Err(MapError::Texture);
        }
        let mut map = Self::new(w, h, camera)?;
        for _ in 0..count {
            let id = u8::try_from(number(next()?)?).map_err(|_| MapError::Texture)?;
            if map.texture(id).is_some() {
                return Err(MapError::Texture);
            }
            let bytes = hex::<768>(next()?)?;
            let texture =
                core::array::from_fn(|i| [bytes[i * 3], bytes[i * 3 + 1], bytes[i * 3 + 2]]);
            map.set_texture(id, texture)?;
        }
        for y in 0..h {
            let row = next()?;
            if !row.is_ascii() || row.len() != 2 * w as usize {
                return Err(MapError::Format);
            }
            for x in 0..w {
                let i = x as usize * 2;
                let [byte] = hex::<1>(&row[i..i + 2])?;
                map.set(
                    x,
                    y,
                    Tile {
                        texture: byte & 127,
                        solid: byte & 128 != 0,
                    },
                )?;
            }
        }
        if parts.next().is_some() {
            return Err(MapError::Format);
        }
        Ok(map)
    }
}
