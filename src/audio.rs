//! Программный микшер моно PCM i16. Частота источников совпадает с частотой выхода.

struct Voice<'a> {
    samples: &'a [i16],
    cursor: usize,
    gain: u8,
    repeat: bool,
}

/// Микшер на N голосов. Хранит ссылки на сэмплы без копирования.
pub struct Mixer<'a, const N: usize> {
    voices: [Option<Voice<'a>>; N],
}

impl<const N: usize> Default for Mixer<'_, N> {
    fn default() -> Self {
        Self {
            voices: [const { None }; N],
        }
    }
}

impl<'a, const N: usize> Mixer<'a, N> {
    /// Запускает звук. Громкость 255 соответствует исходной. Возвращает
    /// номер голоса или None при отсутствии места либо пустом буфере.
    pub fn play(&mut self, samples: &'a [i16], gain: u8, repeat: bool) -> Option<usize> {
        if samples.is_empty() {
            return None;
        }
        let id = self.voices.iter().position(Option::is_none)?;
        self.voices[id] = Some(Voice {
            samples,
            cursor: 0,
            gain,
            repeat,
        });
        Some(id)
    }

    /// Освобождает выбранный голос. Номер можно использовать повторно.
    pub fn stop(&mut self, id: usize) {
        if let Some(slot) = self.voices.get_mut(id) {
            *slot = None;
        }
    }

    /// Перезаписывает выходной буфер, ограничивая сумму диапазоном i16.
    pub fn mix(&mut self, output: &mut [i16]) {
        for sample in output {
            *sample = (self.next_sum() / 255).clamp(i16::MIN as i64, i16::MAX as i64) as i16;
        }
    }

    // До общей регулировки громкости сохраняем запас для смешивания каналов.
    pub(crate) fn next_sum(&mut self) -> i64 {
        let mut sum = 0i64;
        for slot in &mut self.voices {
            let Some(v) = slot else { continue };
            sum += i64::from(v.samples[v.cursor]) * i64::from(v.gain);
            v.cursor += 1;
            if v.cursor == v.samples.len() {
                if v.repeat {
                    v.cursor = 0;
                } else {
                    *slot = None;
                }
            }
        }
        sum
    }
}
