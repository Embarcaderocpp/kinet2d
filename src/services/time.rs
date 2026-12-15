use crate::{resources::Resources, Error, FixedClock, TickBatch};
use core::time::Duration;

struct Timer {
    remaining: u32,
    period: Option<u32>,
}

/// Игровое время с паузой и таймерами в единицах фиксированного шага.
pub struct TimeService {
    clock: FixedClock,
    elapsed: Duration,
    timers: Resources<Timer>,
    paused: bool,
}

impl TimeService {
    /// Резервирует max_timers слотов, ограничивает число догоняющих шагов.
    pub fn new(tick: Duration, max_ticks: u32, max_timers: usize) -> Result<Self, Error> {
        Ok(Self {
            clock: FixedClock::new(tick, max_ticks)?,
            timers: Resources::new(max_timers)?,
            elapsed: Duration::ZERO,
            paused: false,
        })
    }

    /// Меняет режим паузы. Доля неполного шага сохраняется.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        service_log!("paused={paused}");
    }

    /// Время выполненных шагов с насыщением при переполнении.
    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }

    /// Заменяет таймер по ключу. Нулевой период и неизвестный ключ отклоняются.
    pub fn schedule(&mut self, id: usize, ticks: u32, repeat: bool) -> bool {
        ticks > 0
            && self
                .timers
                .insert(
                    id,
                    Timer {
                        remaining: ticks,
                        period: repeat.then_some(ticks),
                    },
                )
                .is_ok()
    }

    /// Отменяет таймер, если он ещё активен.
    pub fn cancel(&mut self, id: usize) -> bool {
        self.timers.remove(id).is_some()
    }

    /// Учитывает время кадра. Обработчик получает (номер шага в кадре с 1, ID)
    /// в хронологическом порядке. Пропущенные шаги и пауза таймеры не продвигают.
    pub fn advance(&mut self, delta: Duration, mut fired: impl FnMut(u32, usize)) -> TickBatch {
        let batch = self
            .clock
            .advance(if self.paused { Duration::ZERO } else { delta });
        service_log!("ticks={} dropped={:?}", batch.ticks, batch.dropped);
        let simulated = self.clock.tick_duration().saturating_mul(batch.ticks);
        self.elapsed = self.elapsed.saturating_add(simulated);
        if self.timers.capacity() == 0 {
            return batch;
        }
        for tick in 1..=batch.ticks {
            for id in 0..self.timers.capacity() {
                let Some(timer) = self.timers.get_mut(id) else {
                    continue;
                };
                timer.remaining -= 1;
                if timer.remaining == 0 {
                    if let Some(period) = timer.period {
                        timer.remaining = period;
                    } else {
                        self.timers.remove(id);
                    }
                    service_log!("timer={id} tick={tick}");
                    fired(tick, id);
                }
            }
        }
        batch
    }
}
