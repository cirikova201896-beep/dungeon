use crate::block::Block;
use crate::levels::Level;
use std::collections::VecDeque;

// виды монстров подземелья
#[derive(Clone, Copy, PartialEq)]
pub enum MonsterKind {
    Shadow,
    Hound,
    Mutant,
    Ghost,
    AngryGhost,        // враждебный призрак
    DisguisedImpostor, // Подражатель в облике обычной собаки
    Impostor,
}
// характеристики монстра
pub struct Monster {
    pub kind: MonsterKind,
    pub name: &'static str,
    pub x: usize,
    pub y: usize,
    pub health: usize,
    pub damage: usize,

    // состояние и направление монстра
    pub chasing: bool,
    pub patrol_direction: usize,

    // ДОБАВЛЕНО: задержка перед дверью и поиск игрока
    pub door_waited: bool,
    pub lost_turns: usize,
}

// поиск пути от монстра до игрока
pub fn chase_step(
    level: &Level,
    monster: &Monster,
    target: (usize, usize),
    range: usize,
) -> Option<(usize, usize)> {
    // Клетки, которые уже проверили
    let mut visited = vec![vec![false; level.width]; level.height];

    // Очередь клеток для проверки
    let mut queue = VecDeque::new();

    queue.push_back((target.0, target.1, 0));
    visited[target.1][target.0] = true;

    while let Some((x, y, distance)) = queue.pop_front() {
        // Ограничиваем расстояние поиска
        if distance >= range {
            continue;
        }

        // Проверяем четыре соседние клетки
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let nx = x as isize + dx;
            let ny = y as isize + dy;

            // Через стены и закрытые двери пройти нельзя
            if !matches!(level.get_block(nx, ny), Block::Floor | Block::OpenDoor) {
                continue;
            }

            let nx = nx as usize;
            let ny = ny as usize;

            // Нашли монстра и возвращаем его следующий шаг
            if nx == monster.x && ny == monster.y {
                return Some((x, y));
            }

            // Не проверяем одну клетку несколько раз
            if visited[ny][nx] {
                continue;
            }

            // Другие монстры тоже мешают движению
            if level.monster_index(nx as isize, ny as isize).is_some() {
                continue;
            }

            visited[ny][nx] = true;
            queue.push_back((nx, ny, distance + 1));
        }
    }

    None
}
