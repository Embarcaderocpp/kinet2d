use crate::{
    graphics::Camera,
    map::{Map, MapError, Tile},
    Collider, Vec2,
};
use alloc::vec::Vec;

/// Один слой. Видимость и участие в столкновениях независимы.
#[derive(Debug)]
pub struct Layer {
    /// Карта слоя, включая его палитру.
    pub map: Map,
    /// Отображать слой.
    pub visible: bool,
    /// Учитывать препятствия.
    pub collidable: bool,
}

impl From<Map> for Layer {
    fn from(map: Map) -> Self {
        Self {
            map,
            visible: true,
            collidable: true,
        }
    }
}

/// Непустая стопка карт с общим началом координат. Слой 0 рисуется первым.
pub struct MapService {
    layers: Vec<Layer>,
    limit: usize,
}

impl MapService {
    /// Создаёт фон и резервирует места под дополнительные слои.
    pub fn new(base: Map, extra: usize) -> Result<Self, MapError> {
        let mut layers = Vec::new();
        layers
            .try_reserve_exact(extra.checked_add(1).ok_or(MapError::Allocation)?)
            .map_err(|_| MapError::Allocation)?;
        service_log!("base size={:?} extra={extra}", base.size());
        layers.push(base.into());
        Ok(Self {
            layers,
            limit: extra + 1,
        })
    }

    /// Генератор получает индексы каждой клетки в порядке строк.
    pub fn generate(
        width: u16,
        height: u16,
        camera: Camera,
        extra: usize,
        mut tile: impl FnMut(u16, u16) -> Tile,
    ) -> Result<Self, MapError> {
        let mut map = Map::new(width, height, camera)?;
        for y in 0..height {
            for x in 0..width {
                map.set(x, y, tile(x, y))?;
            }
        }
        Self::new(map, extra)
    }

    /// Слои от фона к переднему плану.
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// Изменение клеток, свойств и порядка через swap на срезе.
    pub fn layers_mut(&mut self) -> &mut [Layer] {
        &mut self.layers
    }

    /// Добавляет верхний слой. При исчерпании резерва возвращает его владельцу.
    pub fn push(&mut self, layer: Layer) -> Result<usize, Layer> {
        let id = self.layers.len();
        if id == self.limit {
            return Err(layer);
        }
        self.layers.push(layer);
        service_log!("added layer={id}");
        Ok(id)
    }

    /// Снимает слой со сдвигом индексов. Последний слой сохраняется.
    pub fn remove(&mut self, id: usize) -> Option<Layer> {
        (self.layers.len() > 1 && id < self.layers.len()).then(|| {
            service_log!("removed layer={id}");
            self.layers.remove(id)
        })
    }

    /// Пары (индекс слоя, координаты клетки) для сплошных пересечений.
    pub fn overlaps(
        &self,
        center: Vec2,
        shape: Collider,
    ) -> impl Iterator<Item = (usize, (u16, u16))> + '_ {
        self.layers
            .iter()
            .enumerate()
            .filter(|(_, l)| l.collidable)
            .flat_map(move |(id, l)| l.map.overlaps(center, shape).map(move |cell| (id, cell)))
    }
}
