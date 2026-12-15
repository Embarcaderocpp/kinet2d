use crate::audio::Mixer;

/// N голосов эффектов и отдельная музыкальная дорожка. Сэмплы заимствуются.
/// Все коэффициенты громкости лежат в диапазоне 0..=255.
pub struct AudioService<'a, const N: usize> {
    effects: Mixer<'a, N>,
    music: Mixer<'a, 1>,
    /// Общая громкость.
    pub volume: u8,
    /// Громкость звуковых эффектов.
    pub effects_volume: u8,
    /// Громкость музыки.
    pub music_volume: u8,
}
impl<const N: usize> Default for AudioService<'_, N> {
    fn default() -> Self {
        Self {
            effects: Mixer::default(),
            music: Mixer::default(),
            volume: 255,
            effects_volume: 255,
            music_volume: 255,
        }
    }
}
impl<'a, const N: usize> AudioService<'a, N> {
    /// Воспроизводит эффект один раз. None означает пустой источник или занятые голоса.
    pub fn play(&mut self, pcm: &'a [i16], gain: u8) -> Option<usize> {
        let voice = self.effects.play(pcm, gain, false);
        service_log!("play voice={voice:?} gain={gain}");
        voice
    }

    /// Останавливает эффект по номеру голоса.
    pub fn stop(&mut self, voice: usize) {
        service_log!("stop voice={voice}");
        self.effects.stop(voice)
    }

    /// Переключает музыку. Пустая дорожка отклоняется без остановки текущей.
    pub fn play_music(&mut self, pcm: &'a [i16], repeat: bool) -> bool {
        if pcm.is_empty() {
            return false;
        }
        self.stop_music();
        service_log!("music samples={} repeat={repeat}", pcm.len());
        self.music.play(pcm, 255, repeat).is_some()
    }

    /// Останавливает музыку независимо от эффектов.
    pub fn stop_music(&mut self) {
        service_log!("stop music");
        self.music.stop(0)
    }

    /// Заполняет буфер моно PCM i16, ограничивая сумму после сведения.
    pub fn mix(&mut self, output: &mut [i16]) {
        for out in output {
            let sound = self.effects.next_sum() * i64::from(self.effects_volume);
            let music = self.music.next_sum() * i64::from(self.music_volume);
            let value = (sound + music) * i64::from(self.volume) / (255 * 255 * 255);
            *out = value.clamp(i64::from(i16::MIN), i64::from(i16::MAX)) as i16;
        }
    }
}
