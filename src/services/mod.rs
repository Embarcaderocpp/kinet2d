//! Опциональные сервисы. Включите Cargo Feature `services` или отдельные `service-*`.

#[allow(unused_macros)]
macro_rules! service_log {
    ($($arg:tt)*) => {
        #[cfg(feature="logging")]
        {
            use std::io::Write;
            let _ = writeln!(std::io::stderr(), "[{}] {}", module_path!(), format_args!($($arg)*));
        }
    };
}

#[cfg(feature = "service-scene")]
mod scene;
#[cfg(feature = "service-scene")]
pub use scene::*;

#[cfg(feature = "service-render")]
mod render;
#[cfg(feature = "service-render")]
pub use render::*;

#[cfg(feature = "service-physics")]
mod physics;
#[cfg(feature = "service-physics")]
pub use physics::*;

#[cfg(feature = "service-audio")]
mod audio;
#[cfg(feature = "service-audio")]
pub use audio::*;

#[cfg(feature = "service-resource")]
mod resource;
#[cfg(feature = "service-resource")]
pub use resource::*;

#[cfg(feature = "service-input")]
mod input;
#[cfg(feature = "service-input")]
pub use input::*;

#[cfg(feature = "service-event")]
mod event;
#[cfg(feature = "service-event")]
pub use event::*;

#[cfg(feature = "service-time")]
mod time;
#[cfg(feature = "service-time")]
pub use time::*;

#[cfg(feature = "service-map")]
mod map;
#[cfg(feature = "service-map")]
pub use map::*;
