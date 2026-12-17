use crate::block::Block;
use crate::player::Direction;
use std::ops::{Index, IndexMut};
use crate::item::Item;
use crate::monster::{Monster, MonsterKind};

// ДОБАВЛЕНО: 01.12.26 пять уровней подземелья с разными размерами карт.
// ИСПРАВЛЕНО: 07.12.26 все пять карт хранятся здесь
// Уровень 1: Заброшенные коридоры (7х7).
const LEVEL_1: [[Block; 7]; 7] = [
    // Y = 6 (Верхняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 5 (Старт игрока: x=1, Выход: x=5)
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::LockedExit, Block::Wall],
    // Y = 4
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
   // Y = 3
   // ИСПРАВЛЕНО: 08.12.26 первая запертая дверь
    [Block::Wall, Block::Wall, Block::LockedDoor, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 2
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 1
    // ДОБАВЛЕНО: 08.12.26 сундук с бинтом в нижней части карты
    [Block::Wall, Block::Chest(Item::Medkit), Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 0 (Нижняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
];

// Уровень 2: Катакомбы мертвецов (11х11).
const LEVEL_2: [[Block; 11]; 11] = [
    // Y = 10 (Верхняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 9 (Старт игрока: x=1)
    // ДОБАВЛЕНО: 08.12.26 сундук с бинтом в дальней комнате
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Chest(Item::Medkit), Block::Wall],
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
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::LockedExit, Block::Wall],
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
    // ДОБАВЛЕНО: 08.12.26 сундук с бинтом
    [Block::Wall, Block::Wall, Block::Chest(Item::Medkit), Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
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
    [Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::LockedExit, Block::Wall],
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
    // ДОБАВЛЕНО: 08.12.26 сундук с косточкой
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Chest(Item::Bone), Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 2
    // ДОБАВЛЕНО: 09.12.26 три ложные двери
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::PuzzleDoor(2), Block::Wall, Block::PuzzleDoor(3), Block::Wall, Block::Wall, Block::Wall, Block::PuzzleDoor(4), Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall],
    // Y = 1 (Выход: x=1)
    // ДОБАВЛЕНО: 09.12.26 настоящая дверь головоломки
    [Block::Wall, Block::PuzzleDoor(1), Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall],
    // Y = 0 (Нижняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
];

// пункт 4.1 размеры карты
// ИСПРАВЛЕНО: 01.12.26 эти размеры относятся только к пятому уровню
// ИСПРАВЛЕНО: 28.10.26 карта увеличена с 7х6 до 21х15
// ИСПРАВЛЕНО: 18.11.26 карта увеличена до 25х19 и в неё добавлены комнаты
// ИСПРАВЛЕНО: 18.11.26 карта переделана (25х29): больше лабиринта, комнаты маленькие, у каждой есть дверь
// ИЗМЕНЕНО: 07.12.26 перенесла пятую карту из main.rs
const MAP_WIDTH: usize = 25;
const MAP_HEIGHT: usize = 29;

// ИСПРАВЛЕНО: 28.10.26 карта увеличена с 7х6 до 21х15.
// ИСПРАВЛЕНО: 18.11.26 карта 25х29: лабиринт и 8 маленьких комнат 3х3.
// В каждую комнату ведёт дверь (Block::Door), всего дверей 14.
// Первая строка - верхняя (Y = 28), последняя - нижняя (Y = 0).
const MAZE: [[Block; MAP_WIDTH]; MAP_HEIGHT] = [
    // Y = 28 (Верхняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 27
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 26
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 25 (Старт игрока: x=2, y=25, маленькая комната слева сверху)
    // ДОБАВЛЕНО: 08.12.26 сундук с бинтом в отдельной комнате
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Chest(Item::Medkit), Block::Floor, Block::Door, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 24
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 23
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 22
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 21
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 20
    [Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 19
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Wall],
    // Y = 18
    [Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 17
    [Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Wall],
    // Y = 16
    [Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 15
    [Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 14
    [Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 13
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 12
    [Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 11
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 10
    [Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall],
    // Y = 9
    [Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 8
    [Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 7
    [Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 6
    [Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Door, Block::Wall, Block::Door, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
    // Y = 5
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 4
    [Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall],
    // Y = 3
    [Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall],
    // Y = 2
    [Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 1 (Выход: x=15, y=1)
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::LockedExit, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 0 (Нижняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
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
    // ДОБАВЛЕНО: 08.12.26 предметы на уровне (x, y, предмет)
    items: Vec<(usize, usize, Item)>,
    // ДОБАВЛЕНО: 14.12.26 монстры текущего уровня
    pub monsters: Vec<Monster>,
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
            // ДОБАВЛЕНО: 14.12.26 размещение монстров по уровням
            monsters: match number {
                1 => vec![
                Monster {
                    kind: MonsterKind::Shadow,
                    name: "Тень",
                    x: 5,
                    y: 3,
                    health: 2,
                    damage: 1,
                    chasing: false,
                    patrol_direction: 0,
                    door_waited: false,
                    lost_turns: 0,
                },
                ],
                
                // ДОБАВЛЕНО: 15.12.26 монстры остальных этажей
                2 => vec![
                Monster {
                    kind: MonsterKind::Hound,
                    name: "Оборотень",
                    x: 8,
                    y: 5,
                    health: 3,
                    damage: 1,
                    chasing: false,
                    patrol_direction: 0,
                    door_waited: false,
                    lost_turns: 0,
                },
                ],
                
                3 => vec![
                Monster {
                    kind: MonsterKind::Mutant,
                    name: "Заражённый пёс",
                    x: 10,
                    y: 7,
                    health: 4,
                    damage: 2,
                    chasing: false,
                    patrol_direction: 0,
                    door_waited: false,
                    lost_turns: 0,
                },
                ],

                4 => vec![
                Monster {
                    kind: MonsterKind::Ghost,
                    name: "Призрачный страж",
                    x: 11,
                    y: 13,
                    health: 5,
                    damage: 2,
                    chasing: false,
                    patrol_direction: 0,
                    door_waited: false,
                    lost_turns: 0,
                },
                ],
                
                5 => vec![
                Monster {
                    kind: MonsterKind::DisguisedImpostor,
                    name: "Собака",
                    x: 3,
                    y: 25,
                    health: 8,
                    damage: 2,
                    chasing: false,
                    patrol_direction: 0,
                    door_waited: false,
                    lost_turns: 0,
                },
                ],
                _ => Vec::new(),
            },
            // ДОБАВЛЕНО: 08.12.26 размещение предметов на карте
            // ИСПРАВЛЕНО: 08.12.26 предметы распределены по пяти уровням
            // ДОБАВЛЕНО: 09.12.26 ключи выходов на каждом уровне
            items: match number {
                1 => vec![
                // ДОБАВЛЕНО: 14.12.26 начальное оружие.
                (1, 4, Item::WoodenSword),
                (3, 4, Item::Key),
                (5, 1, Item::Note(1)),
                (4, 1, Item::ExitKey(1)),
                ],
                2 => vec![
                (1, 1, Item::Note(2)),
                (9, 7, Item::Bone),
                (7, 9, Item::ExitKey(2)),
                (2, 9, Item::IronSword), // ДОБАВЛЕНО: 15.12.26
                ],
                3 => vec![
                (9, 9, Item::Note(3)),(7, 3, Item::ExitKey(3)),
                ],
                4 => vec![
                (16, 17, Item::Note(4)),
                (4, 15, Item::ExitKey(4)),
                (3, 19, Item::CursedSword), // ДОБАВЛЕНО: 15.12.26
                ],
                5 => vec![
                (19, 7, Item::Note(5)),
                (3, 5, Item::Bone),
                (8, 3, Item::ExitKey(5)),
                ],
                _ => Vec::new(),
            },
        }
    }

    // Блок по координатам. Всё за границей текущей карты считается стеной.
    // !!!! убрать супер и изучить трейт Index и IndexMut
    // ИСПРАВЛЕНО: 07.12.26 убрала super и добавила обращение через Index
    pub fn get_block(&self, x: isize, y: isize) -> Block {
        if x < 0 || y < 0 || x >= self.width as isize || y >= self.height as isize {
            return Block::Wall;
        }
        self[(x as usize, y as usize)]
    }

    // ДОБАВЛЕНО: 14.12.26 поиск живого монстра по координатам
    pub fn monster_index(&self, x: isize, y: isize) -> Option<usize> {
        self.monsters.iter().position(|monster| {
            monster.x as isize == x
            && monster.y as isize == y
            && monster.health > 0
        })
    }
    
    // ДОБАВЛЕНО: 08.12.26 поиск номера предмета по координатам
    fn item_index(&self, x: usize, y: usize) -> Option<usize> {
        self.items.iter().position(|&(item_x, item_y, _)| {
            item_x == x && item_y == y
        })
    }

    // ДОБАВЛЕНО: 08.12.26 какой предмет находится в клетке
    pub fn item_at(&self, x: usize, y: usize) -> Option<Item> {
        let index = self.item_index(x, y)?;
        Some(self.items[index].2)
    }

    // ДОБАВЛЕНО: 15.12.26 размещение выброшенного предмета на карте
    pub fn drop_item(&mut self, x: usize, y: usize, item: Item) -> bool {
        if self.item_at(x, y).is_some() {
            return false;
        }
        self.items.push((x, y, item));
        true
    }

    // ДОБАВЛЕНО: 08.12.26 забираем предмет с карты
    pub fn take_item(&mut self, x: usize, y: usize) -> Option<Item> {
        let index = self.item_index(x, y)?;
        let (_, _, item) = self.items.remove(index);
        Some(item)
    }
}

// ДОБАВЛЕНО: 07.12.26 трейт Index по замечанию препода
impl Index<(usize, usize)> for Level {
    type Output = Block;

    fn index(&self, (x, y): (usize, usize)) -> &Block {
        // Первая строка карты соответствует верхней координате Y
        &self.map[self.height - 1 - y][x]
    }
}

// ДОБАВЛЕНО: 07.12.26 трейт IndexMut по замечанию препода
impl IndexMut<(usize, usize)> for Level {
    fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut Block {
        &mut self.map[self.height - 1 - y][x]
    }
}

// ДОБАВЛЕНО: 01.12.26 получение уровня по номеру.
// Статический массив переводим в Vec<Vec<Block>>, чтобы карты разных размеров
// можно было хранить в одной структуре. Карта по-прежнему хранит блоки, а не символы.
pub fn get_level(number: usize) -> Option<Level> {
    match number {
        1 => Some(Level::new(1, "Заброшенные коридоры",
            LEVEL_1.iter().map(|row| row.to_vec()).collect(), 1, 5)),
        2 => Some(Level::new(2, "Катакомбы мертвецов",
            LEVEL_2.iter().map(|row| row.to_vec()).collect(), 1, 9)),
        3 => Some(Level::new(3, "Ядовитые глубины",
            LEVEL_3.iter().map(|row| row.to_vec()).collect(), 1, 13)),
        4 => Some(Level::new(4, "Обитель призраков",
            LEVEL_4.iter().map(|row| row.to_vec()).collect(), 1, 19)),
        // Уровень 5: Сердце кошмара (25х29)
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
pub fn print_transition(current: &Level, next: &Level) {
    println!("\nУРОВЕНЬ {} ПРОЙДЕН!", level_number(current.number));
    println!("За зелёной дверью вы обнаружили лестницу, ведущую глубже.\n");
    println!("\x1B[95m{}\x1B[0m", STAIRS);
    println!("\nВы спускаетесь ниже...");
    println!("ЭТАЖ {} – {}", level_number(next.number), next.name.to_uppercase());
    println!("Нажмите Enter, чтобы продолжить...");
}
