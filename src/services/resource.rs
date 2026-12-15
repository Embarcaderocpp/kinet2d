use crate::{platform::Platform, resources::Resources, Error};
use alloc::vec::Vec;

/// Ошибка ключа либо загрузчика.
#[derive(Debug, PartialEq, Eq)]
pub enum LoadError<E> {
    /// Ключ превышает лимит.
    InvalidId,
    /// Ресурс не загружен, слот остался свободным.
    Source(E),
}

impl<E: core::fmt::Display> core::fmt::Display for LoadError<E> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidId => f.write_str("invalid resource id"),
            Self::Source(e) => e.fmt(f),
        }
    }
}
impl<E: core::error::Error> core::error::Error for LoadError<E> {}

/// Типизированный кэш. Идентичность ресурса определяется его числовым ключом.
pub struct ResourceService<T> {
    cache: Resources<T>,
}

impl<T> ResourceService<T> {
    /// Создаёт таблицу ключей от 0 до count − 1.
    pub fn new(count: usize) -> Result<Self, Error> {
        Ok(Self {
            cache: Resources::new(count)?,
        })
    }

    /// Чтение без запуска загрузчика.
    pub fn get(&self, id: usize) -> Option<&T> {
        self.cache.get(id)
    }

    /// Вызывает загрузчик только при первом успешном заполнении слота.
    pub fn load_with<E>(
        &mut self,
        id: usize,
        load: impl FnOnce() -> Result<T, E>,
    ) -> Result<&T, LoadError<E>> {
        if id >= self.cache.capacity() {
            return Err(LoadError::InvalidId);
        }
        if self.cache.get(id).is_none() {
            service_log!("cache miss id={id}");
            let value = load().map_err(|error| {
                service_log!("load failed id={id}");
                LoadError::Source(error)
            })?;
            self.cache
                .insert(id, value)
                .map_err(|_| LoadError::InvalidId)?;
        } else {
            service_log!("cache hit id={id}");
        }
        Ok(self.cache.get(id).expect("filled slot"))
    }

    /// Удаляет запись и освобождает ресурс. Возвращает false для пустого слота.
    pub fn release(&mut self, id: usize) -> bool {
        let removed = self.cache.remove(id).is_some();
        service_log!("release id={id} removed={removed}");
        removed
    }
}

impl ResourceService<Vec<u8>> {
    /// Загружает байты файла через адаптер ОС. Для смены пути сначала освободите ID.
    pub fn load<P: Platform>(
        &mut self,
        id: usize,
        host: &P,
        path: &str,
    ) -> Result<&[u8], LoadError<P::Error>> {
        self.load_with(id, || host.read(path)).map(Vec::as_slice)
    }
}
