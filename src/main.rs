mod exit;
mod wall;
mod levels; // ДОБАВЛЕНО: 01.12.26 уровни подземелья
mod block;
mod player;

use std::io;
use exit::Position;
use block::Block;
use player::{Player, Step};

// размеры кадра 
const FRAME_WIDTH: usize = 26;
const FRAME_HEIGHT: usize = 14;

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