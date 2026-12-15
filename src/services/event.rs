use crate::{events::Queue, Error};
use alloc::vec::Vec;

/// Почтовые ящики подсистем. Каждому числовому адресу соответствует кольцевая FIFO.
pub struct EventService<T> {
    queues: Vec<Queue<T>>,
}

impl<T> EventService<T> {
    /// Резервирует очереди с заданными ёмкостями. Позиция в срезе задаёт адрес.
    pub fn new(capacities: &[usize]) -> Result<Self, Error> {
        let mut queues = Vec::new();
        queues
            .try_reserve_exact(capacities.len())
            .map_err(|_| Error::Allocation)?;
        for &capacity in capacities {
            queues.push(Queue::new(capacity)?);
        }
        Ok(Self { queues })
    }

    /// При неверном адресе или переполнении возвращает событие отправителю.
    pub fn send(&mut self, to: usize, event: T) -> Result<(), T> {
        let result = match self.queues.get_mut(to) {
            Some(q) => q.send(event),
            None => Err(event),
        };
        service_log!("send to={to} accepted={}", result.is_ok());
        result
    }

    /// Читает старейшее событие адресата.
    pub fn receive(&mut self, at: usize) -> Option<T> {
        self.queues.get_mut(at)?.receive()
    }

    /// Доставляет копию каждому адресату. При нехватке места все очереди сохраняются.
    pub fn broadcast(&mut self, event: T) -> Result<(), T>
    where
        T: Copy,
    {
        if self.queues.is_empty() || self.queues.iter().any(Queue::is_full) {
            service_log!("broadcast rejected");
            return Err(event);
        }
        service_log!("broadcast recipients={}", self.queues.len());
        for queue in &mut self.queues {
            queue.send(event)?;
        }
        Ok(())
    }
}
