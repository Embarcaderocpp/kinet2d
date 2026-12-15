# kinet2d

`kinet2d` — встраиваемая библиотека на Rust для 2D-игр с фиксированным шагом. В базовой сборке доступны симуляция, карты, программная графика, звук, события, ресурсы и интерфейс платформы. Библиотека работает без внешних зависимостей. Для визуального проектирования карт включите отдельный модуль `gui`.

## Запуск редактора на localhost

```sh
cargo run --offline --features gui --example editor -- --serve
```

Откройте [http://localhost:7878/](http://localhost:7878/) на том же компьютере. Для другого порта и собственной карты добавьте после `--serve` параметры `--port 9000 meadow.k2m`. Сервер слушает только локальный интерфейс. Сохраните изменения через браузер перед перезагрузкой страницы. Остановка сервера — Ctrl+C.

## Сервисы v-0.3

Флаг `services` включает все девять сервисов. Можно выбрать отдельные флаги, например `service-time`, `service-input` и `service-event`. Базовая сборка и сервисы работают с `no_std + alloc`.

```sh
cargo run --offline --features services --example services
cargo bench --offline --features services --bench scenes
```

В примере персонаж доходит до стены, отправляет событие звуковому сервису и попадает в кадр. Стенд проверяет число выделений памяти в игровом цикле. [Пример работы девяти сервисов](examples/services.rs) · [Руководство по сервисам](docs/guide.md#сервисный-слой)

## Быстрый старт с картой

Из каталога проекта выполните команды по порядку.

```sh
cargo run --offline --features std --example map
cargo run --offline --features gui --example editor -- meadow.k2m
```

Первая команда создаёт карту из кода и отрисовывает её в `scene.ppm`. Вторая создаёт автономный `kinet2d-editor.html`. Откройте его в браузере, выберите вид сбоку, сверху или под углом, поменяйте текстуры и коллизии и сохраните файл `map.k2m`. Для встроенной сцены с островом запустите `cargo run --offline --features gui --example editor` без пути к карте.

Загрузите результат в Rust командой `cargo run --offline --features std --example map -- map.k2m`. Укажите путь к скачанному файлу. [Описание модулей и редактора](docs/guide.md) · [Пример на Rust](examples/map.rs)

## Подключение к игре

Понадобятся Rust 1.85 или новее и Cargo. Распакуйте архив и поместите каталог `kinet2d/` рядом с каталогом своей игры. Добавьте зависимость в `Cargo.toml` игры.

```toml
[dependencies]
kinet2d = { path = "../kinet2d" }
```

Библиотека использует `core` и `alloc`. В обычной игре на `std` уже есть аллокатор. При интеграции в `no_std` его предоставляет приложение.

## Первый игровой шаг

В этом примере игрок проходит одну единицу за два тика. Его здоровье хранится вместе с сущностью как `u16`. Лимит коллайдеров равен нулю, поэтому мир выделяет память только под сущности и их данные.

```rust
use core::time::Duration;
use kinet2d::{Error, FixedClock, Vec2, World};

fn main() -> Result<(), Error> {
    let mut world = World::with_capacity(256, 0)?;
    let player = world.spawn(Vec2::ZERO, Vec2::from_raw(128, 0), 100_u16)?;
    let mut clock = FixedClock::new(Duration::from_millis(10), 4)?;

    let frame = clock.advance(Duration::from_millis(25));
    for _ in 0..frame.ticks {
        world.step();
    }

    let body = world.body(player).unwrap();
    assert_eq!(body.position.to_units(), (1.0, 0.0));
    assert_eq!(frame.remainder, Duration::from_millis(5));
    Ok(())
}
```

## Пример игры и проверка

Запустите из каталога `kinet2d/`. Консольный пример воспроизводит восемь кадров разной длины. Игрок подбирает монету и упирается в стену. Обработчик контакта возвращает его к границе стены и обнуляет скорость.

```sh
cargo run --offline --example collect
```

Ожидаемый вывод — `Тиков 20, счёт 1, позиция игрока (6.0, 0.0)`. В примере видны фильтры слоёв, обработка контакта и безопасное удаление сущности после обхода. [Исходный код примера](examples/collect.rs)

```sh
cargo test --offline --all-features
cargo bench --offline --bench scenes
cargo doc --offline --all-features --no-deps --open
```

Первая команда проверяет механику и пример из Rustdoc. Вторая измеряет время, память и число вызовов аллокатора. Третья открывает справочник публичного API. Устройство хранилища, ограничения физики и результаты замеров собраны в отдельном руководстве. [Архитектура и производительность](docs/guide.md)
