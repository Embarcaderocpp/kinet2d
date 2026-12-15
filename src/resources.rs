//! Хранилище по стабильным числовым ключам, например для текстур или звуков.
use crate::Error;
use alloc::vec::Vec;

/// Таблица ресурсов с прямым доступом O(1). Ключ назначает приложение.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resources<T>(Vec<Option<T>>);

impl<T> Resources<T> {
    /// Резервирует ячейки с ключами от 0 до count − 1.
    pub fn new(count: usize) -> Result<Self, Error> {
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(count)
            .map_err(|_| Error::Allocation)?;
        slots.resize_with(count, || None);
        Ok(Self(slots))
    }

    /// Число доступных ключей, включая пустые слоты.
    pub fn capacity(&self) -> usize {
        self.0.len()
    }

    /// Изменяемая ссылка на занятый слот.
    pub fn get_mut(&mut self, key: usize) -> Option<&mut T> {
        self.0.get_mut(key)?.as_mut()
    }

    /// Возвращает предыдущий ресурс. Ошибка содержит переданное значение.
    pub fn insert(&mut self, key: usize, value: T) -> Result<Option<T>, T> {
        match self.0.get_mut(key) {
            Some(slot) => Ok(slot.replace(value)),
            None => Err(value),
        }
    }

    /// Доступ к загруженному ресурсу.
    pub fn get(&self, key: usize) -> Option<&T> {
        self.0.get(key)?.as_ref()
    }

    /// Забирает объект, сохраняя остальные ключи.
    pub fn remove(&mut self, key: usize) -> Option<T> {
        self.0.get_mut(key)?.take()
    }

    /// Загруженные ресурсы в порядке возрастания ключей.
    pub fn iter(&self) -> impl Iterator<Item = (usize, &T)> {
        self.0
            .iter()
            .enumerate()
            .filter_map(|(key, item)| Some((key, item.as_ref()?)))
    }
}
