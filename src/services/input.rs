/// Код клавиши, кнопки мыши или кнопки указанного геймпада.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Клавиша от 0 до 255.
    Key(u8),
    /// Кнопка мыши от 0 до 7.
    Mouse(u8),
    /// Номер контроллера и номер кнопки от 0 до 31.
    Pad(usize, u8),
}

/// Изменение состояния, полученное от оконной системы или драйвера.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
    /// Кнопка и новое состояние (true при нажатии).
    Button(Button, bool),
    /// Экранные координаты указателя.
    Pointer(i32, i32),
    /// Приращение колеса мыши.
    Wheel(i32),
    /// Контроллер, ось от 0 до 7 и её значение.
    Axis(usize, usize, i16),
    /// Сброс удерживаемых кнопок и осей при потере фокуса.
    FocusLost,
    /// Отключение контроллера.
    Disconnect(usize),
}

/// Состояние цифрового ввода в одном кадре.
#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub struct ButtonState {
    /// Удерживается сейчас.
    pub down: bool,
    /// Было нажатие с начала кадра.
    pub pressed: bool,
    /// Было отпускание с начала кадра.
    pub released: bool,
}

/// Ввод от клавиатуры, мыши и P контроллеров. События передаёт приложение.
pub struct InputService<const P: usize = 4> {
    keyboard: [ButtonState; 256],
    mouse: [ButtonState; 8],
    pads: [[ButtonState; 32]; P],
    axes: [[i16; 8]; P],
    pointer: (i32, i32),
    wheel: i32,
}
impl<const P: usize> Default for InputService<P> {
    fn default() -> Self {
        Self {
            keyboard: [ButtonState::default(); 256],
            mouse: [ButtonState::default(); 8],
            pads: [[ButtonState::default(); 32]; P],
            axes: [[0; 8]; P],
            pointer: (0, 0),
            wheel: 0,
        }
    }
}

impl ButtonState {
    fn set(&mut self, down: bool) {
        self.pressed |= down && !self.down;
        self.released |= !down && self.down;
        self.down = down;
    }
}
impl<const P: usize> InputService<P> {
    /// Сбрасывает признаки переходов и колесо перед вводом очередного кадра.
    pub fn begin_frame(&mut self) {
        for button in self
            .keyboard
            .iter_mut()
            .chain(&mut self.mouse)
            .chain(self.pads.iter_mut().flatten())
        {
            button.pressed = false;
            button.released = false;
        }
        self.wheel = 0;
    }

    /// Состояние кнопки либо None для неизвестного кода.
    pub fn button(&self, key: Button) -> Option<ButtonState> {
        match key {
            Button::Key(i) => Some(self.keyboard[i as usize]),
            Button::Mouse(i) => self.mouse.get(i as usize).copied(),
            Button::Pad(p, i) => self.pads.get(p)?.get(i as usize).copied(),
        }
    }

    /// Последние экранные координаты указателя.
    pub fn pointer(&self) -> (i32, i32) {
        self.pointer
    }

    /// Суммарная прокрутка за кадр.
    pub fn wheel(&self) -> i32 {
        self.wheel
    }

    /// Значение оси геймпада.
    pub fn axis(&self, pad: usize, index: usize) -> Option<i16> {
        self.axes.get(pad)?.get(index).copied()
    }

    /// Применяет событие. Возвращает false при неизвестном коде устройства или кнопки.
    pub fn apply(&mut self, event: Input) -> bool {
        service_log!("input {event:?}");
        match event {
            Input::Button(key, down) => {
                let button = match key {
                    Button::Key(i) => self.keyboard.get_mut(i as usize),
                    Button::Mouse(i) => self.mouse.get_mut(i as usize),
                    Button::Pad(p, i) => self.pads.get_mut(p).and_then(|b| b.get_mut(i as usize)),
                };
                let Some(button) = button else {
                    return false;
                };
                button.set(down);
            }
            Input::Pointer(x, y) => self.pointer = (x, y),
            Input::Wheel(delta) => self.wheel = self.wheel.saturating_add(delta),
            Input::Axis(p, i, value) => {
                let Some(axis) = self.axes.get_mut(p).and_then(|a| a.get_mut(i)) else {
                    return false;
                };
                *axis = value;
            }
            Input::Disconnect(p) => {
                let Some(keys) = self.pads.get_mut(p) else {
                    return false;
                };
                for key in keys {
                    key.set(false);
                }
                self.axes[p] = [0; 8];
            }
            Input::FocusLost => {
                for key in self
                    .keyboard
                    .iter_mut()
                    .chain(&mut self.mouse)
                    .chain(self.pads.iter_mut().flatten())
                {
                    key.set(false);
                }
                self.axes.fill([0; 8]);
                self.wheel = 0;
            }
        }
        true
    }
}
