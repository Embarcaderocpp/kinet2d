use super::MapService;
use crate::{Collider, Contact, ContactStats, Entity, Vec2, World, SUBPIXELS};

/// Контакт с картой или другой сущностью.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Collision {
    /// Тело остановилось перед границей сплошной клетки.
    Tile {
        /// Двигавшаяся сущность.
        entity: Entity,
        /// Индекс слоя.
        layer: usize,
        /// Клетка препятствия.
        cell: (u16, u16),
    },
    /// Пересечение тел после перемещения.
    Bodies(Contact),
}

/// Перемещает тела в самом World. Карта проверяется вдоль X, затем Y.
/// Тела должны начинать шаг вне препятствий. Динамические контакты разрешает игра.
#[derive(Default)]
pub struct PhysicsService {
    /// Ускорение за тик. Применяется ко всем телам, ноль по умолчанию.
    pub acceleration: Vec2,
}

impl PhysicsService {
    /// Выполняет один полный шаг вместо World::step. Возвращает статистику пар тел.
    pub fn step<T>(
        &self,
        world: &mut World<T>,
        maps: &MapService,
        mut emit: impl FnMut(Collision),
    ) -> ContactStats {
        world.motion(|entity, pos, vel, shape| {
            *vel = vel.saturating_add(self.acceleration);
            let Some(shape) = shape else {
                *pos = pos.saturating_add(*vel);
                return;
            };
            for axis in [Axis::X, Axis::Y] {
                let speed = axis.component(*vel);
                if speed == 0 {
                    continue;
                }
                let target = axis.component(*pos).saturating_add(speed);
                let hit = axis.sweep(maps, *pos, target, shape);
                if let Some((stop, layer, cell)) = hit {
                    service_log!("blocked entity={entity:?} layer={layer} cell={cell:?}");
                    axis.set(pos, stop);
                    axis.set(vel, 0);
                    emit(Collision::Tile {
                        entity,
                        layer,
                        cell,
                    });
                } else {
                    axis.set(pos, target);
                }
            }
        });
        let stats = world.visit_contacts(|contact, _, _| emit(Collision::Bodies(contact)));
        service_log!("step bodies={} contacts={}", world.len(), stats.contacts);
        stats
    }
}

#[derive(Clone, Copy)]
enum Axis {
    X,
    Y,
}
impl Axis {
    fn component(self, v: Vec2) -> i32 {
        match self {
            Self::X => v.x,
            Self::Y => v.y,
        }
    }
    fn set(self, v: &mut Vec2, value: i32) {
        match self {
            Self::X => v.x = value,
            Self::Y => v.y = value,
        }
    }

    // Проверяем только полосу, через которую проходит передняя грань AABB.
    fn sweep(
        self,
        maps: &MapService,
        pos: Vec2,
        target: i32,
        shape: Collider,
    ) -> Option<(i32, usize, (u16, u16))> {
        let start = self.component(pos);
        if target == start {
            return None;
        }
        let forward = target > start;
        let half = shape.half_size();
        let extent = i64::from(self.component(half));
        let offset = if forward { extent } else { -extent };
        let lo = i64::from(start.min(target)) + offset;
        let hi = i64::from(start.max(target)) + offset;
        let other = match self {
            Self::X => Self::Y,
            Self::Y => Self::X,
        };
        let center = i64::from(other.component(pos));
        let radius = i64::from(other.component(half));
        let (left, right, top, bottom) = match self {
            Self::X => (lo, hi, center - radius, center + radius),
            Self::Y => (center - radius, center + radius, lo, hi),
        };
        let mut nearest = None;
        let mut limit = i64::from(target);
        for (index, layer) in maps
            .layers()
            .iter()
            .enumerate()
            .filter(|(_, l)| l.collidable)
        {
            for cell in layer.map.solid_rect(left, right, top, bottom) {
                let coord = match self {
                    Self::X => cell.0,
                    Self::Y => cell.1,
                };
                let edge = (i64::from(coord) + i64::from(!forward)) * i64::from(SUBPIXELS);
                let stop = edge - offset;
                if (forward && stop >= i64::from(start) && stop < limit)
                    || (!forward && stop <= i64::from(start) && stop > limit)
                {
                    limit = stop;
                    nearest = Some((stop as i32, index, cell));
                }
            }
        }
        nearest
    }
}
