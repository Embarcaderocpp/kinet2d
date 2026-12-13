//! Граница ОС. Для платформы без std приложение реализует свой адаптер.
use alloc::vec::Vec;
use core::time::Duration;

/// Часы и доступ к файлам хоста.
pub trait Platform {
    /// Ошибка файловой системы.
    type Error;
    /// Монотонное время от начала работы адаптера.
    fn elapsed(&self) -> Duration;
    /// Читает файл целиком.
    fn read(&self, path: &str) -> Result<Vec<u8>, Self::Error>;
    /// Записывает файл с заменой содержимого.
    fn write(&self, path: &str, data: &[u8]) -> Result<(), Self::Error>;
}

/// Системный адаптер стандартной библиотеки.
#[cfg(feature = "std")]
pub struct Native(std::time::Instant);

#[cfg(feature = "std")]
impl Default for Native {
    fn default() -> Self {
        Self(std::time::Instant::now())
    }
}

#[cfg(feature = "std")]
impl Platform for Native {
    type Error = std::io::Error;
    fn elapsed(&self) -> Duration {
        self.0.elapsed()
    }
    fn read(&self, path: &str) -> Result<Vec<u8>, Self::Error> {
        std::fs::read(path)
    }
    fn write(&self, path: &str, data: &[u8]) -> Result<(), Self::Error> {
        std::fs::write(path, data)
    }
}
