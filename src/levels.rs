use crate::block::Block;
use crate::{Direction, MAZE};

// ДОБАВЛЕНО: 01.12.26 пять уровней подземелья с разными размерами карт.
// Первые четыре карты хранятся здесь, пятая - готовая карта из main.rs.

// Уровень 1: Заброшенные коридоры (7х7).
const LEVEL_1: [[Block; 7]; 7] = [
    // Y = 6 (Верхняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 5 (Старт игрока: x=1, Выход: x=5)
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Exit, Block::Wall],
    // Y = 4
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 3
    [Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 2
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 1
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 0 (Нижняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
];

// Уровень 2: Катакомбы мертвецов (11х11).
const LEVEL_2: [[Block; 11]; 11] = [
    // Y = 10 (Верхняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 9 (Старт игрока: x=1)
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 8
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Door, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 7
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 6
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 5
    [Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall],
    // Y = 4
    [Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 3
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 2
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Door, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 1 (Выход: x=9)
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Exit, Block::Wall],
    // Y = 0 (Нижняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
];

// Уровень 3: Ядовитые глубины (15х15).
const LEVEL_3: [[Block; 15]; 15] = [
    // Y = 14 (Верхняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 13 (Старт игрока: x=1)
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 12
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 11
    [Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 10
    [Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 9
    [Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Door, Block::Wall],
    // Y = 8
    [Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 7
    [Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 6
    [Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 5
    [Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall],
    // Y = 4
    [Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall],
    // Y = 3
    [Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall],
    // Y = 2
    [Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall],
    // Y = 1 (Выход: x=13)
    [Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Exit, Block::Wall],
    // Y = 0 (Нижняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
];

// Уровень 4: Обитель призраков (19х21).
const LEVEL_4: [[Block; 19]; 21] = [
    // Y = 20 (Верхняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 19 (Старт игрока: x=1)
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall],
    // Y = 18
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall],
    // Y = 17
    [Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 16
    [Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 15
    [Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall],
    // Y = 14
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 13
    [Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 12
    [Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 11
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 10
    [Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 9
    [Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 8
    [Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 7
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 6
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 5
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall],
    // Y = 4
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 3
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 2
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall],
    // Y = 1 (Выход: x=1)
    [Block::Wall, Block::Exit, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall],
    // Y = 0 (Нижняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
];

// ДОБАВЛЕНО: 01.12.26 данные одного уровня.
// Vec нужен, потому что размеры карт разные, а структура Level одна на все уровни.
pub struct Level {
    pub number: usize,
    pub name: &'static str,
    pub width: usize,
    pub height: usize,
    pub map: Vec<Vec<Block>>,
    pub start_x: usize,
    pub start_y: usize,
    pub direction: Direction,
}

impl Level {
    // Создаём уровень. Размеры берём из самой карты.
    fn new(number: usize, name: &'static str, map: Vec<Vec<Block>>, start_x: usize, start_y: usize) -> Self {
        let height = map.len();
        let width = map[0].len();
        Self {
            number,
            name,
            width,
            height,
            map,
            start_x,
            start_y,
            direction: Direction::East,
        }
    }

    // Блок по координатам. Всё за границей текущей карты считается стеной.
    // !!!! убрать супер и изучить трейт Index и IndexMut
    pub(super) fn get_block(&self, x: isize, y: isize) -> Block {
        if x < 0 || y < 0 || x >= self.width as isize || y >= self.height as isize {
            return Block::Wall;
        }
        // Первая строка карты соответствует верхней координате Y.
        self.map[self.height - 1 - y as usize][x as usize]
    }
}

// ДОБАВЛЕНО: 01.12.26 получение уровня по номеру.
// Статический массив переводим в Vec<Vec<Block>>, чтобы карты разных размеров
// можно было хранить в одной структуре. Карта по-прежнему хранит блоки, а не символы.
pub(super) fn get_level(number: usize) -> Option<Level> {
    match number {
        1 => Some(Level::new(1, "Заброшенные коридоры",
            LEVEL_1.iter().map(|row| row.to_vec()).collect(), 1, 5)),
        2 => Some(Level::new(2, "Катакомбы мертвецов",
            LEVEL_2.iter().map(|row| row.to_vec()).collect(), 1, 9)),
        3 => Some(Level::new(3, "Ядовитые глубины",
            LEVEL_3.iter().map(|row| row.to_vec()).collect(), 1, 13)),
        4 => Some(Level::new(4, "Обитель призраков",
            LEVEL_4.iter().map(|row| row.to_vec()).collect(), 1, 19)),
        // Уровень 5: используем готовую карту из main.rs, не копируем её описание.
        5 => Some(Level::new(5, "Сердце кошмара",
            MAZE.iter().map(|row| row.to_vec()).collect(), 2, 25)),
        _ => None,
    }
}

// ДОБАВЛЕНО: 01.12.26 шаблон лестницы (26х14).
// Это отдельный кадр между уровнями, а не блок карты.
const STAIRS: &str = r#"╔════════════════════════╗
║\                      /║
║ \                    / ║
║  \      ______      /  ║
║   \    |______|    /   ║
║    \  /________\  /    ║
║     |/__________\|     ║
║     /____________\     ║
║    /______________\    ║
║   /________________\   ║
║  /__________________\  ║
║ /____________________\ ║
║/______________________\║
╚════════════════════════╝"#;

// Номер уровня для вывода на экран.
fn level_number(number: usize) -> &'static str {
    match number {
        1 => "I",
        2 => "II",
        3 => "III",
        4 => "IV",
        5 => "V",
        _ => "?",
    }
}

// ДОБАВЛЕНО: 01.12.26 вывод перехода на следующий уровень.
// Лестница в фиолетовом цвете
// Ожидание Enter будет в основном игровом цикле при подключении уровней.
pub(super) fn print_transition(current: &Level, next: &Level) {
    println!("\nУРОВЕНЬ {} ПРОЙДЕН!", level_number(current.number));
    println!("За зелёной дверью вы обнаружили лестницу, ведущую глубже.\n");
    println!("\x1B[95m{}\x1B[0m", STAIRS);
    println!("\nВы спускаетесь ниже...");
    println!("ЭТАЖ {} — {}", level_number(next.number), next.name.to_uppercase());
    println!("Нажмите Enter, чтобы продолжить...");
}
