//! Один символ задаёт материал, точку взаимодействия или старт объекта.
//! Ряды записаны в экранном порядке. У боковой камеры Y мира растёт снизу вверх.
use kinet2d::{
    graphics::Camera,
    map::Tile,
    services::{MapService, PhysicsService},
    Collider, Vec2, World, SUBPIXELS,
};
use std::fmt::Write;

struct Level {
    camera: Camera,
    rows: &'static [&'static str],
}

// T — дерево, R — камень, H — дом, : — тропа, = — мост.
// @ — игрок, N — житель, * — предмет задания, L — рычаг, B — разводной мост.
const LEVELS: [Level; 3] = [
    Level {
        camera: Camera::Top,
        rows: &[
            "TTTTTTTTTTTTTTTTTTTTTTT",
            "TT..f..TT...~~...f...TT",
            "T..H...R..*.~~.TT...*.T",
            "T.f..T...f..~~..T..f..T",
            "T..N.:::::::==:::::...T",
            "T..@.:..T...~~..R.:.T.T",
            "T..:::..TT..~~.f..:.T.T",
            "TT.:.f...TT.~~~..::..TT",
            "T..:..R......~~..:..f.T",
            "T..::::::::::==:::..R.T",
            "T.TT.:..TT...~~...TT..T",
            "T..*.:.f..R.~~~.f..T..T",
            "TT..f..TT...~~...T...TT",
            "TTTTTTTTTTTTTTTTTTTTTTT",
        ],
    },
    // # — порода, | — лестница, - — настил.
    Level {
        camera: Camera::Side,
        rows: &[
            ".............................",
            ".........................*...",
            "....................|--------",
            "....................|......##",
            "...........*........|......##",
            "......|-----------------...##",
            "......|....................##",
            "......|................*...##",
            "....---------------|-------##",
            "........####.......|.....####",
            "........####.......|.....####",
            "..@.N..............|.....####",
            "#############################",
            "#############################",
        ],
    },
    Level {
        camera: Camera::Angled,
        rows: &[
            "~~~~~~~.....~~~",
            "~~~~~~..TT.*.~~",
            "~~~~~~.R..:..~~",
            "~~~~~~~..::.~~~",
            "~~~~~~~~B~~~~~~",
            "~..TT..~B~...~~",
            "..H..f..:.=..L~",
            ".f.N::::::=::.~",
            "...@.:..T.~...~",
            "~.T..:.T..~~~~~",
            "~~..f:...R..~~~",
            "~~~..::::...~~~",
            "~~~~..T..TT.~~~",
            "~~~~~.....~~~~~",
        ],
    },
];

fn symbol(level: &Level, x: usize, y: usize) -> u8 {
    level.rows[y].as_bytes()[x]
}

fn material(ch: u8) -> Tile {
    let texture = match ch {
        b'~' | b'B' => 3,
        b'=' | b'-' | b'|' => 7,
        b'T' => 5,
        b'R' | b'#' => 6,
        b'f' => 8,
        b':' => 2,
        _ => 1,
    };
    Tile {
        texture,
        solid: matches!(ch, b'~' | b'#' | b'T' | b'R' | b'H'),
    }
}

const DIRECTIONS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

// Карты статичны. Вычисляем на сервере четыре допустимых шага из каждой клетки.
// Битовая маска в браузере позволяет двигаться без запроса на каждый шаг.
fn movement(level: &Level) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let w = level.rows[0].len();
    let h = level.rows.len();
    let side = level.camera == Camera::Side;
    let world_y = |y: usize| if side { h - 1 - y } else { y };
    let maps = MapService::generate(w as u16, h as u16, level.camera, 0, |x, y| {
        material(symbol(level, x as usize, world_y(y as usize)))
    })?;
    let mut world = World::with_capacity(1, 1)?;
    let id = world.spawn(Vec2::ZERO, Vec2::ZERO, ())?;
    world.set_collider(id, Collider::new(Vec2::from_raw(90, 90))?)?;
    let physics = PhysicsService::default();
    let mut moves = vec![0; w * h];
    for y in 0..h {
        for x in 0..w {
            let from = symbol(level, x, y);
            if material(from).solid {
                continue;
            }
            let origin = Vec2::from_units(x as i32, world_y(y) as i32)
                .saturating_add(Vec2::from_raw(SUBPIXELS / 2, SUBPIXELS / 2));
            for (bit, (dx, dy)) in DIRECTIONS.iter().copied().enumerate() {
                let nx = (x as i32 + dx) as usize;
                let ny = (y as i32 + dy) as usize;
                if nx >= w || ny >= h {
                    continue;
                }
                let to = symbol(level, nx, ny);
                if side {
                    let supported =
                        ny + 1 < h && matches!(symbol(level, nx, ny + 1), b'#' | b'-' | b'|');
                    if to == b'-' || (!supported && to != b'|') {
                        continue;
                    }
                    if dy != 0 && (if dy < 0 { from } else { to }) != b'|' {
                        continue;
                    }
                }
                let velocity = Vec2::from_units(dx, if side { -dy } else { dy });
                let body = world.body_mut(id).unwrap();
                *body.position = origin;
                *body.velocity = velocity;
                physics.step(&mut world, &maps, |_| {});
                if world.body(id).unwrap().position == origin.saturating_add(velocity) {
                    moves[y * w + x] |= 1 << bit;
                }
            }
        }
    }
    Ok(moves)
}

pub fn export() -> Result<String, Box<dyn std::error::Error>> {
    let mut js = String::from("const levels=[");
    for level in &LEVELS {
        let (a, b) = level.camera.project(1, 0);
        let (c, d) = level.camera.project(0, 1);
        let sign = if level.camera == Camera::Side { -1 } else { 1 };
        let collision = if level.camera == Camera::Angled {
            let solid: Vec<u8> = level
                .rows
                .iter()
                .flat_map(|row| row.bytes())
                .map(|ch| u8::from(material(ch).solid))
                .collect();
            format!("solid:{solid:?}")
        } else {
            format!("moves:{:?}", movement(level)?)
        };
        write!(
            js,
            "{{rows:{:?},{collision},basis:[{a},{b},{},{}]}},",
            level.rows,
            c * sign,
            d * sign
        )?;
    }
    js.push_str("];");
    Ok(js)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    fn reachable(level: &Level, moves: &[u8], start: usize, bridge: bool) -> Vec<bool> {
        let w = level.rows[0].len();
        let mut seen = vec![false; moves.len()];
        seen[start] = true;
        let mut queue = VecDeque::from([start]);
        while let Some(i) = queue.pop_front() {
            for (bit, (dx, dy)) in DIRECTIONS.iter().copied().enumerate() {
                if moves[i] & (1 << bit) == 0 {
                    continue;
                }
                let x = (i as i32 % w as i32 + dx) as usize;
                let y = (i as i32 / w as i32 + dy) as usize;
                if !bridge && symbol(level, x, y) == b'B' {
                    continue;
                }
                let next = y * w + x;
                if !seen[next] {
                    seen[next] = true;
                    queue.push_back(next);
                }
            }
        }
        seen
    }

    #[test]
    fn quest_routes_and_returns() {
        for level in &LEVELS {
            assert!(level
                .rows
                .iter()
                .all(|row| row.is_ascii() && row.len() == level.rows[0].len()));
            let tiles = level.rows.concat();
            assert_eq!(tiles.matches('@').count(), 1);
            assert_eq!(tiles.matches('N').count(), 1);
            let player = tiles.find('@').unwrap();
            let npc = tiles.find('N').unwrap();
            let moves = movement(level).unwrap();
            assert!(reachable(level, &moves, player, false)[npc]);
            let mut start = npc;
            if level.camera == Camera::Angled {
                let closed = reachable(level, &moves, npc, false);
                start = tiles.find('L').unwrap();
                assert!(closed[start]);
                assert!(!closed[tiles.find('*').unwrap()]);
            }
            let open = reachable(level, &moves, start, true);
            assert_eq!(
                tiles.matches('*').count(),
                if level.camera == Camera::Angled { 1 } else { 3 }
            );
            for (goal, _) in tiles.match_indices('*') {
                assert!(open[goal], "unreachable goal {goal} in {:?}", level.camera);
                assert!(reachable(level, &moves, goal, true)[npc]);
            }
        }
    }
}
