//! Общий пошаговый цикл. Карта хранит и препятствия, и предметы.
use kinet2d::{graphics::Camera, map::Tile, services::MapService, Collider, Vec2, SUBPIXELS};
use std::io::{self, BufRead};

pub fn play(rows: &[&str], limit: usize) -> Result<(), Box<dyn std::error::Error>> {
    let mut remaining = 0;
    let mut player = (0, 0);
    let mut level = MapService::generate(
        rows[0].len() as u16,
        rows.len() as u16,
        Camera::Top,
        0,
        |x, y| {
            let symbol = rows[y as usize].as_bytes()[x as usize];
            let texture = match symbol {
                b'#' => 6,
                b'~' => 3,
                b'=' => 7,
                b'X' => 8,
                b'$' => {
                    remaining += 1;
                    2
                }
                b'@' => {
                    player = (x, y);
                    1
                }
                _ => 1,
            };
            Tile {
                texture,
                solid: matches!(symbol, b'#' | b'~'),
            }
        },
    )?;
    let shape = Collider::new(Vec2::from_raw(96, 96))?;
    let mut input = io::stdin().lock().lines();
    let mut turns = limit;
    println!("@ — вы, X — выход. WASD + Enter, Q — выход из игры.");
    loop {
        let map = &level.layers()[0].map;
        let (width, height) = map.size();
        for y in 0..height {
            for x in 0..width {
                let symbol = if (x, y) == player {
                    '@'
                } else {
                    match map.get(x, y).unwrap().texture {
                        6 => '#',
                        3 => '~',
                        7 => '=',
                        8 => 'X',
                        2 => '$',
                        _ => '.',
                    }
                };
                print!("{symbol}");
            }
            println!();
        }
        println!("Ходов осталось {turns}, монет на карте {remaining}");
        if turns == 0 {
            println!("Ходы закончились.");
            return Ok(());
        }
        let Some(line) = input.next() else {
            return Ok(());
        };
        for key in line?.bytes() {
            let (dx, dy) = match key.to_ascii_lowercase() {
                b'w' => (0, -1),
                b's' => (0, 1),
                b'a' => (-1, 0),
                b'd' => (1, 0),
                b'q' => return Ok(()),
                _ => continue,
            };
            let next = (
                player.0.saturating_add_signed(dx),
                player.1.saturating_add_signed(dy),
            );
            let center = Vec2::from_units(next.0.into(), next.1.into())
                .saturating_add(Vec2::from_raw(SUBPIXELS / 2, SUBPIXELS / 2));
            if level.overlaps(center, shape).next().is_some() {
                continue;
            }
            let map = &mut level.layers_mut()[0].map;
            let Some(tile) = map.get(next.0, next.1) else {
                continue;
            };
            player = next;
            turns -= 1;
            if tile.texture == 2 {
                remaining -= 1;
                map.set(
                    next.0,
                    next.1,
                    Tile {
                        texture: 1,
                        solid: false,
                    },
                )?;
            }
            if tile.texture == 8 && remaining == 0 {
                println!("Победа за {} ходов!", limit - turns);
                return Ok(());
            }
            if turns == 0 {
                break;
            }
        }
    }
}
