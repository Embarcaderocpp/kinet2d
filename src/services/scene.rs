use super::MapService;
use crate::{
    map::{Map, MapError},
    resources::Resources,
    Error, World,
};

/// Отдельный мир и карты. Идентификаторы объектов локальны для этой сцены.
pub struct Scene<T = ()> {
    /// Сущности текущего уровня.
    pub world: World<T>,
    /// Слои уровня.
    pub maps: MapService,
}

/// Причина отказа при загрузке сцены.
#[derive(Debug, PartialEq, Eq)]
pub enum SceneError {
    /// Индекс вне диапазона или уже занят.
    Slot,
    /// Неверная карта или ошибка резервирования слоёв.
    Map(MapError),
    /// Ошибка создания мира.
    World(Error),
}
impl core::fmt::Display for SceneError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Slot => f.write_str("scene slot unavailable"),
            Self::Map(e) => e.fmt(f),
            Self::World(e) => e.fmt(f),
        }
    }
}
impl core::error::Error for SceneError {}

/// Реестр сцен. Переключение меняет только активный индекс.
pub struct SceneService<T = ()> {
    slots: Resources<Scene<T>>,
    active: Option<usize>,
}

impl<T> SceneService<T> {
    /// Резервирует заданное число слотов.
    pub fn new(count: usize) -> Result<Self, Error> {
        Ok(Self {
            slots: Resources::new(count)?,
            active: None,
        })
    }

    /// Устанавливает готовую сцену. Первая сцена активируется автоматически.
    pub fn create(&mut self, id: usize, scene: Scene<T>) -> Result<(), SceneError> {
        if id >= self.slots.capacity() || self.slots.get(id).is_some() {
            return Err(SceneError::Slot);
        }
        self.slots.insert(id, scene).map_err(|_| SceneError::Slot)?;
        self.active.get_or_insert(id);
        service_log!("created scene={id}");
        Ok(())
    }

    /// Загружает K2M1 в новый мир с лимитами сущностей и коллайдеров.
    /// При ошибке активная сцена и содержимое слотов сохраняются.
    pub fn load(
        &mut self,
        id: usize,
        text: &str,
        entities: usize,
        colliders: usize,
        extra_layers: usize,
    ) -> Result<(), SceneError> {
        let map = text.parse::<Map>().map_err(SceneError::Map)?;
        let maps = MapService::new(map, extra_layers).map_err(SceneError::Map)?;
        let world = World::with_capacity(entities, colliders).map_err(SceneError::World)?;
        self.create(id, Scene { world, maps })
    }

    /// Выбирает загруженную сцену.
    pub fn switch(&mut self, id: usize) -> Result<(), SceneError> {
        self.slots.get(id).ok_or(SceneError::Slot)?;
        self.active = Some(id);
        service_log!("activated scene={id}");
        Ok(())
    }

    /// Индекс выбранной сцены.
    pub fn active_id(&self) -> Option<usize> {
        self.active
    }

    /// Активная сцена для чтения.
    pub fn active(&self) -> Option<&Scene<T>> {
        self.slots.get(self.active?)
    }

    /// Эксклюзивный доступ для обновления.
    pub fn active_mut(&mut self) -> Option<&mut Scene<T>> {
        self.slots.get_mut(self.active?)
    }

    /// Возвращает владение сценой. После выгрузки активной выберите следующую явно.
    pub fn unload(&mut self, id: usize) -> Option<Scene<T>> {
        if self.active == Some(id) {
            self.active = None;
        }
        let scene = self.slots.remove(id);
        service_log!("unload scene={id} found={}", scene.is_some());
        scene
    }
}
