use super::MapService;
use crate::{graphics::Camera, Body, Entity, Error, Vec2, World, SUBPIXELS};
use alloc::vec::Vec;

/// Вид объекта. Текстуры берутся из палитры фонового слоя.
#[derive(Debug, Clone, Copy)]
pub struct Sprite {
    /// Номер материала, 0 означает прозрачность.
    pub texture: u8,
    /// Меньшие значения рисуются раньше.
    pub order: i16,
    /// Скрытый объект не занимает места в списке рисования.
    pub visible: bool,
}

struct Command {
    id: Entity,
    sprite: Sprite,
    center: (i64, i64),
}

/// Выбор проекции, отсечение и сортировка объектов в заранее выделенном буфере.
pub struct RenderService {
    /// None выбирает камеру фонового слоя.
    pub camera: Option<Camera>,
    /// Экранный центр клетки (0,0).
    pub origin: (i32, i32),
    commands: Vec<Command>,
    limit: usize,
}

impl RenderService {
    /// Максимальное число одновременно видимых спрайтов.
    pub fn new(limit: usize) -> Result<Self, Error> {
        let mut commands = Vec::new();
        commands
            .try_reserve_exact(limit)
            .map_err(|_| Error::Allocation)?;
        Ok(Self {
            commands,
            limit,
            origin: (0, 0),
            camera: None,
        })
    }

    /// Преобразует субпиксели в экранные пиксели с учётом центра клетки.
    fn project(&self, camera: Camera, pos: Vec2) -> (i64, i64) {
        let unit = i64::from(SUBPIXELS);
        let x = i64::from(pos.x) - unit / 2;
        let y = i64::from(pos.y) - unit / 2;
        let (a, b) = camera.project(1, 0);
        let (c, d) = camera.project(0, 1);
        let project = |a: i32, b: i32| (i64::from(a) * x + i64::from(b) * y).div_euclid(unit);
        (
            i64::from(self.origin.0) + project(a, c),
            i64::from(self.origin.1) + project(b, d),
        )
    }

    /// Рисует видимые слои и объекты в RGB-буфер. При равном порядке
    /// сортирует по экранной высоте и ID. Возвращает число спрайтов.
    /// При переполнении возвращает EntityLimit до записи первого пикселя.
    pub fn render<T>(
        &mut self,
        maps: &MapService,
        world: &World<T>,
        width: usize,
        target: &mut [[u8; 3]],
        mut sprite: impl FnMut(Body<'_, T>) -> Option<Sprite>,
    ) -> Result<usize, Error> {
        if width == 0 || target.is_empty() || target.len() % width != 0 {
            return Err(Error::InvalidLimits);
        }
        let base = &maps.layers()[0].map;
        let camera = self.camera.unwrap_or(base.camera);
        let size = (width, target.len() / width);
        self.commands.clear();
        for body in world.bodies() {
            let id = body.entity;
            let center = self.project(camera, body.position);
            let Some(sprite) = sprite(body) else {
                continue;
            };
            if !sprite.visible
                || !camera.in_view(sprite.texture, center, size)
                || base.texture(sprite.texture).is_none()
            {
                continue;
            }
            if self.commands.len() == self.limit {
                service_log!("sprite limit exceeded limit={}", self.limit);
                return Err(Error::EntityLimit);
            }
            self.commands.push(Command { id, sprite, center });
        }
        self.commands
            .sort_unstable_by_key(|cmd| (cmd.sprite.order, cmd.center.1, cmd.id));
        for layer in maps.layers().iter().filter(|layer| layer.visible) {
            camera.render(&layer.map, self.origin, width, target);
        }
        for cmd in &self.commands {
            camera.blit(base, cmd.sprite.texture, cmd.center, size, target);
        }
        service_log!("camera={camera:?} sprites={}", self.commands.len());
        Ok(self.commands.len())
    }
}
