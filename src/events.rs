//! Ограниченные очереди входных команд и выходных событий приложения.
use crate::Error;
use alloc::collections::VecDeque;

/// FIFO без вытеснения. При переполнении отправитель получает событие обратно.
pub struct Queue<T> {
    items: VecDeque<T>,
    limit: usize,
}

impl<T> Queue<T> {
    /// Резервирует память на весь срок службы.
    pub fn new(limit: usize) -> Result<Self, Error> {
        let mut items = VecDeque::new();
        items
            .try_reserve_exact(limit)
            .map_err(|_| Error::Allocation)?;
        Ok(Self { items, limit })
    }

    /// Следующая отправка потребует предварительного чтения.
    pub fn is_full(&self) -> bool {
        self.items.len() == self.limit
    }

    /// Добавляет событие в конец очереди.
    pub fn send(&mut self, event: T) -> Result<(), T> {
        if self.is_full() {
            return Err(event);
        }
        self.items.push_back(event);
        Ok(())
    }

    /// Извлекает самое раннее событие.
    pub fn receive(&mut self) -> Option<T> {
        self.items.pop_front()
    }
}

/// Два независимых канала для связи движка с приложением.
pub struct Events<I, O> {
    /// Команды от приложения.
    pub input: Queue<I>,
    /// Уведомления для приложения.
    pub output: Queue<O>,
}

impl<I, O> Events<I, O> {
    /// Задаёт максимальную длину каждой очереди.
    pub fn new(input: usize, output: usize) -> Result<Self, Error> {
        Ok(Self {
            input: Queue::new(input)?,
            output: Queue::new(output)?,
        })
    }
}
