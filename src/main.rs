mod exit;
mod wall;
mod levels; // ДОБАВЛЕНО: 01.12.26 уровни подземелья

use std::io;
use exit::Position;
use levels::Level; // ДОБАВЛЕНО: 01.12.26 структура уровня подземелья

// пункт 4.1 размеры карты
// ИСПРАВЛЕНО: 01.12.26 эти размеры относятся только к пятому уровню
// ИСПРАВЛЕНО: 28.10.26 карта увеличена с 7х6 до 21х15
// ИСПРАВЛЕНО: 18.11.26 карта увеличена до 25х19 и в неё добавлены комнаты
// ИСПРАВЛЕНО: 18.11.26 карта переделана (25х29): больше лабиринта, комнаты маленькие, у каждой есть дверь
const MAP_WIDTH: usize = 25;
const MAP_HEIGHT: usize = 29;

// размеры кадра 
const FRAME_WIDTH: usize = 26;
const FRAME_HEIGHT: usize = 14;

// ЗАМЕЧАНИЕ 1: "Карта должна хранить блоки, а не символы". ИСПРАВЛЕНО: 14.10.26
// ДОПОЛНЕНО 28.10.26: Добавлен блок Exit, до него нужно дойти.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Block {
    Wall,   // Стена (#)
    Floor,  // Пол (.)
    Exit,   // Выход (X)
    // ДОБАВЛЕНО: 18.11.26 двери. Дверь в карте всегда хранится закрытой (Door),
    // а открыта она или нет, помнит игрок. Открытая дверь (OpenDoor) получается только в block_at.
    Door,     // Закрытая дверь (+), открывается командой O
    OpenDoor, // Открытая дверь (/), закрывается командой C
}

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
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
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
    [Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Floor, Block::Door, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Exit, Block::Wall, Block::Floor, Block::Floor, Block::Floor, Block::Wall, Block::Floor, Block::Wall, Block::Floor, Block::Wall],
    // Y = 0 (Нижняя граница карты)
    [Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall, Block::Wall],
];

// ЗАМЕЧАНИЕ 6: "Надо выводить не больше 13." ИСПРАВЛЕНО: 14.10.26
// ИСПРАВЛЕНО: 28.10.26 вместо жёстких координат (BLOCKS) теперь 13 слотов обзора.
// ИСПРАВЛЕНО: 18.11.26 названия слотов убраны, они были нужны только для списка блоков.
const VIEW: [(Position, isize, isize); 13] = [
    (Position::A, 3, -2),
    (Position::B, 3,  2),
    (Position::C, 3, -1),
    (Position::D, 3,  1),
    (Position::E, 3,  0),
    (Position::F, 2, -1),
    (Position::G, 2,  1),
    (Position::H, 2,  0),
    (Position::I, 1, -1),
    (Position::J, 1,  1),
    (Position::K, 1,  0),
    (Position::L, 0, -1),
    (Position::M, 0,  1),
];

// ЗАМЕЧАНИЕ 3: "Через типаж в derive" ИСПРАВЛЕНО: 14.10.26
#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}
// !!!!!!!!! ИСПРАВЛЕНО: 01.12.26 get_block перенесён в levels.rs!! теперь блок берём из текущей карты, а не только из MAZE.

// Блок по координатам. Всё, что за границей карты, считается стеной.
// Координаты isize, потому что клетка рядом с игроком может быть с минусом.
//fn get_block(x: isize, y: isize) -> Block {
   // if x < 0 || y < 0 || x >= MAP_WIDTH as isize || y >= MAP_HEIGHT as isize {
      //  return Block::Wall;
    //}
    // Первая строка MAZE это верхняя (Y = MAP_HEIGHT - 1), поэтому индекс считаем с конца.
  //  MAZE[MAP_HEIGHT - 1 - y as usize][x as usize]
//}

// ДОБАВЛЕНО: 18.11.26 результат шага: прошли, упёрлись в стену или в закрытую дверь
#[derive(Debug, Clone, Copy, PartialEq)]
enum Step {
    Moved,
    Wall,
    ClosedDoor,
}

// пункт 3 игрок
// Координаты и направление находятся внутри структуры
struct Player {
    x: usize,
    y: usize,
    direction: Direction,
    // ДОБАВЛЕНО: 01.12.26 текущий уровень подземелья
    level: Level,
    // ДОБАВЛЕНО: 18.11.26 какие клетки карты уже открыты (типо туман войны), индексы [y][x]
    // ИСПРАВЛЕНО: 01.12.26 размер зависит от текущей карты
    seen: Vec<Vec<bool>>,
    // ДОБАВЛЕНО: 18.11.26 какие двери уже открыты, индексы [y][x]
    // ИСПРАВЛЕНО: 01.12.26 размер зависит от текущей карты
    open_doors: Vec<Vec<bool>>,
}

// методы игрока (Создание игрока)
impl Player {
      // ИСПРАВЛЕНО: 28.10.26  игрок смотрит на восток, там длинный коридор
    // ИСПРАВЛЕНО: 01.12.26 стартовые координаты и направление берём из уровня
    fn new(level: Level) -> Self {
        let mut player = Self {
            x: level.start_x,
            y: level.start_y,
            direction: level.direction,
            seen: vec![vec![false; level.width]; level.height],
            open_doors: vec![vec![false; level.width]; level.height],
            level,
        };
        // стартовая клетка и всё вокруг неё сразу открыты
        player.reveal();
        player
    }

    // ДОБАВЛЕНО: 01.12.26 загрузка следующего уровня.
    // Координаты, направление, туман войны и двери меняются для новой карты
    fn load_level(&mut self, level: Level) {
        self.x = level.start_x;
        self.y = level.start_y;
        self.direction = level.direction;
        self.seen = vec![vec![false; level.width]; level.height];
        self.open_doors = vec![vec![false; level.width]; level.height];
        self.level = level;
        self.reveal();
    }

    // ДОБАВЛЕНО: 18.11.26 открывает клетку игрока и 8 клеток вокруг неё,
    // чтобы за нами на карте оставался след из пола и стен коридора
    fn reveal(&mut self) {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let nx = self.x as isize + dx;
                let ny = self.y as isize + dy;
                // ИСПРАВЛЕНО: 01.12.26 проверяем границы текущего уровня
                if nx >= 0 && ny >= 0 && nx < self.level.width as isize && ny < self.level.height as isize {
                    self.seen[ny as usize][nx as usize] = true;
                }
            }
        }
    }

    // Куда смотрит игрок и где у него правая рука: ((вперёд), (вправо)).
    fn vectors(&self) -> ((isize, isize), (isize, isize)) {
        match self.direction {
            Direction::North => ((0, 1), (1, 0)),
            Direction::East => ((1, 0), (0, -1)),
            Direction::South => ((0, -1), (-1, 0)),
            Direction::West => ((-1, 0), (0, 1)),
        }
    }

    // Координаты клетки относительно игрока:
    // forward это на сколько клеток вперёд, side это на сколько вправо (минус = влево).
    fn cell_at(&self, forward: isize, side: isize) -> (isize, isize) {
        let ((fx, fy), (rx, ry)) = self.vectors();
        (
            self.x as isize + fx * forward + rx * side,
            self.y as isize + fy * forward + ry * side,
        )
    }

    // ЗАМЕЧАНИЕ 2: "Всё движения и повороты сократить и упростить"
    // ИСПРАВЛЕНО: 28.10.26 один метод на все 4 клавиши, и движение теперь идёт относительно взгляда
    fn step(&mut self, forward: isize, side: isize) -> Step {
        let (new_x, new_y) = self.cell_at(forward, side);

        // ИСПРАВЛЕНО: 18.11.26 закрытая дверь не пускает, как стена, но сообщение у неё своё
        match self.block_at(new_x, new_y) {
            Block::Wall => return Step::Wall,
            Block::Door => return Step::ClosedDoor,
            _ => {}
        }
        self.x = new_x as usize;
        self.y = new_y as usize;
        // ДОБАВЛЕНО: 18.11.26 после каждого шага открываем карту вокруг игрока
        self.reveal();
        Step::Moved
    }

    // ДОБАВЛЕНО: 18.11.26 блок с учётом открытых дверей (get_block про двери ничего не знает)
    fn block_at(&self, x: isize, y: isize) -> Block {
        let block = self.level.get_block(x, y);
        // если это дверь, то клетка точно внутри карты, индексы безопасны
        if block == Block::Door && self.open_doors[y as usize][x as usize] {
            return Block::OpenDoor;
        }
        block
    }

    // ДОБАВЛЕНО: 18.11.26 что находится прямо перед игроком
    fn block_ahead(&self) -> Block {
        let (x, y) = self.cell_at(1, 0);
        self.block_at(x, y)
    }

    // ДОБАВЛЕНО: 18.11.26 открыть (true) или закрыть (false) дверь прямо перед игроком
    fn set_door_ahead(&mut self, open: bool) {
        let (x, y) = self.cell_at(1, 0);
        if self.level.get_block(x, y) == Block::Door {
            self.open_doors[y as usize][x as usize] = open;
        }
    }

    // Поворот направо
    fn turn_right(&mut self) {
        self.direction = match self.direction {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        };
    }

    // Поворот налево
    fn turn_left(&mut self) {
        self.direction = match self.direction {
            Direction::North => Direction::West,
            Direction::West => Direction::South,
            Direction::South => Direction::East,
            Direction::East => Direction::North,
        };
    }

    // !!!! Название направления для вывода
    fn direction_name(&self) -> &str {
        match self.direction {
            Direction::North => "Север",
            Direction::East => "Восток",
            Direction::South => "Юг",
            Direction::West => "Запад",
        }
    }

    // Символ игрока на карте
    fn symbol(&self) -> char {
        match self.direction {
            Direction::North => '^',
            Direction::East => '>',
            Direction::South => 'v',
            Direction::West => '<',
        }
    }
}

// пункт 12: кадр, который показывает стены и дверь перед игроком.
struct Frame {
    pixels: [[char; FRAME_WIDTH]; FRAME_HEIGHT],
    // ДОБАВЛЕНО: 18.11.26 какие символы кадра выводить зелёным (дверь выхода)
    green: [[bool; FRAME_WIDTH]; FRAME_HEIGHT],
}

// ДОБАВЛЕНО: 18.11.26 часть шаблона двери (рамка, ручка, низ), а не стена вокруг неё.
// Нужна, чтобы покрасить только дверь, а не весь блок.
// !!! ОТ ПРЕПОДА: функция не должна зависить от символов картинки, надо проверять дверь/не дверь через карту и сравнение блоков
fn is_door_symbol(chars: &[char], x: usize) -> bool {
    match chars[x] {
        '╭' | '╮' | '─' | '│' | '◆' | '=' | '⌒' => true,
        // нижняя черта двери это ряд '_' между двумя боковыми сторонами двери
        '_' => {
            let mut left = x;
            while left > 0 && chars[left - 1] == '_' {
                left -= 1;
            }
            let mut right = x;
            while right + 1 < chars.len() && chars[right + 1] == '_' {
                right += 1;
            }
            left > 0 && right + 1 < chars.len() && chars[left - 1] == '│' && chars[right + 1] == '│'
        }
        _ => false,
    }
}

impl Frame {
    // Пустой кадр: только рамка
    fn new() -> Self {
        let mut pixels = [[' '; FRAME_WIDTH]; FRAME_HEIGHT];

        for x in 1..FRAME_WIDTH - 1 {
            pixels[0][x] = '═';
            pixels[FRAME_HEIGHT - 1][x] = '═';
        }
        for y in 1..FRAME_HEIGHT - 1 {
            pixels[y][0] = '║';
            pixels[y][FRAME_WIDTH - 1] = '║';
        }
        pixels[0][0] = '╔';
        pixels[0][FRAME_WIDTH - 1] = '╗';
        pixels[FRAME_HEIGHT - 1][0] = '╚';
        pixels[FRAME_HEIGHT - 1][FRAME_WIDTH - 1] = '╝';

        Self {
            pixels,
            green: [[false; FRAME_WIDTH]; FRAME_HEIGHT],
        }
    }

    //шаблон поверх кадра
    // ИСПРАВЛЕНО: 18.11.26 exit = true, если это дверь выхода: её рисуем зелёной
    fn overlay(&mut self, template: &str, exit: bool) {
        for (y, line) in template.lines().enumerate() {
            if y >= FRAME_HEIGHT {
                break;
            }
            let chars: Vec<char> = line.chars().collect(); // !!!!!!!!!!!!!
            for (x, &symbol) in chars.iter().enumerate() {
                if x >= FRAME_WIDTH {
                    break;
                }
                if symbol != '`' {
                    self.pixels[y][x] = symbol;
                    // цвет задаём заново, чтобы ближняя стена закрашивала дальнюю дверь
                    self.green[y][x] = exit && is_door_symbol(&chars, x);
                }
            }
        }
    }

    // Вывод кадра на экран
    // ИСПРАВЛЕНО: 18.11.26 зелёные символы выводятся через цветной код ANSI (92 - ярко-зелёный)
    // ОТ ПРЕПОДА: Лучше использовать стандартный трейт
    fn print(&self) {
        for y in 0..FRAME_HEIGHT {
            let mut line = String::new(); // !!!!!!!!!! ОТ ПРЕПОДА: почему не использовать просто print вместо накопления в line?
            for x in 0..FRAME_WIDTH {
                if self.green[y][x] {
                    line.push_str("\x1B[92m");
                    line.push(self.pixels[y][x]);
                    line.push_str("\x1B[0m");
                } else {
                    line.push(self.pixels[y][x]);
                }
            }
            println!("{}", line);
        }
    }
}

// пункт 12: то, что игрок видит перед собой.
fn render_view(player: &Player) {
    let mut frame = Frame::new();

    for (pos, forward, side) in VIEW {
        let (block_x, block_y) = player.cell_at(forward, side);

        // ИСПРАВЛЕНО: 18.11.26 закрытая дверь рисуется шаблоном двери, открытая это просто проём
        //ОТ ПРЕПОДА: можно немного упростить если использовать match как expression для присвоения
        // в переменную а ветку пустую Floor | OpenDoor через оператор continue
        match player.block_at(block_x, block_y) {
            Block::Wall => frame.overlay(wall::get_wall_template(pos), false),
            Block::Door => frame.overlay(exit::get_door_template(pos), false),
            // дверь выхода зелёная, обычные двери комнат обычного цвета
            Block::Exit => frame.overlay(exit::get_door_template(pos), true),
            Block::Floor | Block::OpenDoor => {}
        }
    }

    frame.print();
}

// пункт 4.4 вывод карты подземелья
// ИСПРАВЛЕНО: 28.10.26 вынесено в отдельную функцию, чтобы main был короче
fn print_map(player: &Player) {
    println!("\nКарта подземелья (▒ - не исследовано, + - дверь, / - открытая дверь, X - выход):");

    // ИСПРАВЛЕНО: 01.12.26 выводим карту текущего уровня с её размерами
    // Строки идут сверху вниз (Y = height - 1 сверху, Y = 0 снизу)
    for row in (0..player.level.height).rev() {
        let mut line = String::new();
        for col in 0..player.level.width {
            // ИСПРАВЛЕНО: 14.10.26 (отрисовка через match по enum Block, а не через as_bytes)
            let symbol = if col == player.x && row == player.y {
                player.symbol()
            } else if !player.seen[row][col] {
                // ДОБАВЛЕНО: 18.11.26 клетки, где игрок ещё не был, закрыты решёткой
                '▒'
            } else {
                match player.block_at(col as isize, row as isize) {
                    Block::Wall => '#',
                    Block::Floor => '.',
                    Block::Exit => 'X',
                    Block::Door => '+',
                    Block::OpenDoor => '/',
                }
            };
            // ДОБАВЛЕНО: 18.11.26 выход на карте тоже зелёный
            if symbol == 'X' {
                line.push_str("\x1B[92mX\x1B[0m");
            } else {
                line.push(symbol);
            }
            line.push(' ');
        }
        println!("{}", line);
    }
}

// пункт 4.1 координаты игрока
// ИСПРАВЛЕНО: 28.10.26 и тоже вынесено в отдельную функцию.
// ИСПРАВЛЕНО: 18.11.26 список "Блоки перед игроком" убран, так как теперь есть вид от 1 лица.
fn print_coordinates(player: &Player) {
    println!(
        "\nКоординаты: X = {}, Y = {}, направление = {}",
        player.x,
        player.y,
        player.direction_name()
    );
}

// Весь вывод за один ход. Порядок: 1) координаты, 2) стены и выход
// ИСПРАВЛЕНО: 18.11.26 карта больше не выводится каждый ход, только по команде M
fn show(player: &Player) {
    // ДОБАВЛЕНО: 01.12.26 номер и название текущего уровня
    println!("\nУРОВЕНЬ {} — {} ({}х{})", player.level.number,
        player.level.name, player.level.width, player.level.height);
    print_coordinates(player);

    // пункт 12 вид перед игроком (стены и выход из wall.rs и exit.rs)
    println!();
    render_view(player);

    print_door_hint(player);
}

// ДОБАВЛЕНО: 18.11.26 подсказки про двери, которые игрок нашёл рядом с собой
fn print_door_hint(player: &Player) {
    // игрок стоит прямо в проёме открытой двери
    if player.block_at(player.x as isize, player.y as isize) == Block::OpenDoor {
        println!("Вы стоите в дверном проёме.");
    }

    // дверь прямо перед игроком
    match player.block_ahead() {
        Block::Door => println!("Вы нашли дверь! Она закрыта, откройте её командой O."),
        Block::OpenDoor => println!("Перед вами открытая дверь. Её можно закрыть командой C."),
        Block::Exit => println!("Это зелёная дверь выхода! Идите вперёд (W)."),
        _ => {}
    }
}

fn main() {
    println!("ПОДЗЕМЕЛЬЕ");

    // пункт 3 игрок
    // ИСПРАВЛЕНО: 01.12.26 начинаем с первого уровня, а не с карты 25х29
    let first_level = levels::get_level(1).expect("Первый уровень не найден");
    let mut player = Player::new(first_level);

    println!("Найдите выход (X)! Его дверь зелёная.");
    println!("Команды: W - вперёд, S - назад, A - влево, D - вправо | R - повернуть направо, L - налево | O - открыть дверь, C - закрыть дверь | M - карта | Q - выход");
    println!("Карта открывается постепенно, по мере того как вы идёте по подземелью.");

    // первый вывод показываем сразу, до первой команды
    show(&player);

    // пункт 1 ввод и вывод
    loop {
        println!("\nВаш ход:");

        let mut command = String::new();
        // ИСПРАВЛЕНО: 28.10.26 - если ввод закончился (0 байт), выходим, а не крутимся вечно.
        let bytes = io::stdin()
            .read_line(&mut command)
            .expect("Ошибка ввода");
        if bytes == 0 {
            break;
        }

        // пункт 2 клавиши
        let command = command.trim();

        // ЗАМЕЧАНИЕ 4: "В match убрать повторение 'стена, дальше нельзя'" ИСПРАВЛЕНО: 14.10.26
        let mut result = Step::Moved;
        let mut action = "";

        match command {
            // ИСПРАВЛЕНО: 28.10.26 движение относительно взгляда игрока
            // ОТ ПРЕПОДА: Стоит лучше сделать соответствующие функции у игрока (идти вперед, идти влево и т.д)
            // Чтобы не писать здесь магические числа 1 и 0, а просто player.move_forward
            // и тогда как раз функции могут возвращать результат не просто Step::Moved, а, к примеру, Step::MovedForward
            // соответственно action не нужен
            "W" | "w" => { result = player.step(1, 0); action = "вперёд"; }
            "S" | "s" => { result = player.step(-1, 0); action = "назад"; }
            "A" | "a" => { result = player.step(0, -1); action = "влево"; }
            "D" | "d" => { result = player.step(0, 1); action = "вправо"; }

            "R" | "r" => {
                player.turn_right();
                println!("Вы повернули направо!");
            }
            "L" | "l" => {
                player.turn_left();
                println!("Вы повернули налево!");
            }

            // ИСПРАВЛЕНО: 18.11.26 лимит на карту убран, теперь видна только исследованная часть
            "M" | "m" => print_map(&player),

            // ДОБАВЛЕНО: 18.11.26 двери открываются и закрываются по команде (дверь должна быть прямо перед игроком)
            "O" | "o" => match player.block_ahead() {
                Block::Door => {
                    player.set_door_ahead(true);
                    println!("Вы открыли дверь!");
                }
                Block::OpenDoor => println!("Дверь уже открыта."),
                _ => println!("Перед вами нет двери."),
            },
            "C" | "c" => match player.block_ahead() {
                Block::OpenDoor => {
                    player.set_door_ahead(false);
                    println!("Вы закрыли дверь!");
                }
                Block::Door => println!("Дверь уже закрыта."),
                _ => println!("Перед вами нет двери."),
            },

            // УБРАНО: 28.10.26 команды V и E и F больше не нужны, так как стены и выход рисуются автоматически после каждого хода.
            "Q" | "q" => {
                println!("Вы вышли из подземелья.");
                break;
            }

            _ => println!("Неизвестная команда. Попробуйте ещё раз."),
        }

        // ИСПРАВЛЕНО: 14.10.26 единый вывод сообщения о движении, убирает дублирование кода
        if !action.is_empty() {
            // ИСПРАВЛЕНО: 18.11.26 у закрытой двери своё сообщение
            match result {
                Step::Moved => println!("Вы идёте {}!", action),
                Step::Wall => println!("Стена! Дальше нельзя"),
                Step::ClosedDoor => println!("Дверь закрыта! Откройте её командой O."),
            }
        }

        // ДОБАВЛЕНО: 11.11.26, Ура, победа, если игрок дошёл до выхода
        // ИСПРАВЛЕНО: 01.12.26 на уровнях 1-4 выход ведёт на следующий этаж,
        // а на пятом уровне игрок побеждает.
        if player.level.get_block(player.x as isize, player.y as isize) == Block::Exit {
            if let Some(next_level) = levels::get_level(player.level.number + 1) {
                levels::print_transition(&player.level, &next_level);

                // Ждём Enter перед загрузкой следующей карты
                let mut input = String::new();
                if io::stdin().read_line(&mut input).expect("Ошибка ввода") == 0 {
                    break;
                }
                player.load_level(next_level);
            } else {
                println!("\nВы нашли выход! Все пять уровней пройдены. Победа!");
                break;
            }
        }

        // координаты и вид со стенами (после перехода уже на новом уровне)
        show(&player);
    }
}