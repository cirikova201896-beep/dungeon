use crate::block::Block;
use crate::player::Player;
use crate::frame::Frame;
use crate::exit::Position;
use crate::{exit, wall, chest, puzzle, item_view};
use crate::item::Item;
use crate::hud;

// ИЗМЕНЕНО: 07.12.26 вынесла отрисовку подземелья в отдельный файл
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

// ДОБАВЛЕНО: 10.12.26 размер надписи зависит от позиции стены
fn render_wall_mark(frame: &mut Frame, pos: Position, mark: [&str; 7]) {
    match pos {
        // Стена непосредственно перед игроком
        Position::K => {
            frame.write_wall_mark(mark);
        }

        // Стена на расстоянии двух клеток
        Position::H => {
            frame.write_mark_at(11, 6, "///", "91");
            frame.write_mark_at(12, 7, "?", "91");
        }

        // Стена на расстоянии трёх клеток
        Position::E => {
            frame.write_mark_at(12, 6, "?", "31");
        }

        // Стены слева
        Position::L | Position::I => {
            frame.write_mark_at(1, 5, "///", "91");
            frame.write_mark_at(1, 6, "//", "91");
            frame.write_mark_at(2, 8, "~", "91");
        }

        // Стены справа
        Position::M | Position::J => {
            frame.write_mark_at(22, 5, "///", "91");
            frame.write_mark_at(23, 6, "//", "91");
            frame.write_mark_at(23, 8, "~", "91");
        }

        // Остальные позиции пока без надписей
        _ => {}
    }
}

// ДОБАВЛЕНО: 10.12.26 проверка видимости предмета впереди
fn item_path_clear(player: &Player, distance: isize) -> bool {
    // Проверяем клетки между игроком и предметом
    for forward in 1..distance {
        let (x, y) = player.cell_at(forward, 0);

        match player.block_at(x, y) {
            Block::Floor | Block::OpenDoor => {}
            _ => return false,
        }
    }

    true
}

// пункт 12: то, что игрок видит перед собой.
fn render_view(player: &Player) {
    let mut frame = Frame::new();

    // ДОБАВЛЕНО: 10.12.26 распределение предметов по глубине кадра
    let item_here = player.level.item_at(player.x, player.y);

    let (near_size, near_bottom, middle_bottom, far_bottom) = match item_here {
        Some(Item::Key) | Some(Item::ExitKey(_)) => (2, 9, 8, 7),
        Some(_) => (2, 8, 7, 6),
        None => (1, 12, 9, 8),
    };

    for (pos, forward, side) in VIEW {
        let (block_x, block_y) = player.cell_at(forward, side);

        // ИСПРАВЛЕНО: 18.11.26 закрытая дверь рисуется шаблоном двери, открытая это просто проём
        // ОТ ПРЕПОДА: можно немного упростить если использовать match как expression для присвоения
        // в переменную а ветку пустую Floor | OpenDoor через оператор continue
        // ИСПРАВЛЕНО: 07.12.26 match возвращает шаблон блока
        let block = player.block_at(block_x, block_y);

        let template = match block {
            Block::Wall => wall::get_wall_template(pos),
            // ИСПРАВЛЕНО: 09.12.26 добавлены двери головоломки
            Block::Door | Block::LockedDoor | Block::LockedExit
            |Block::Exit | Block::PuzzleDoor(_) => exit::get_door_template(pos),

            // ДОБАВЛЕНО: 08.12.26 сундук прямо перед игроком
            Block::Chest(_) | Block::OpenChest => {
                if pos != Position::K {
                    continue;
                }
                chest::get_chest_template(block == Block::OpenChest)
            }

            // ДОБАВЛЕНО: 10.12.26 отображение предметов на полу
            Block::Floor | Block::OpenDoor => {
                if let Some(item) = player.level.item_at(
                    block_x as usize,
                    block_y as usize,
                ) {
                    match pos {
                        // Предмет непосредственно впереди
                        Position::K => {
                            item_view::draw(&mut frame, item, near_size, 12, near_bottom);
                        }
                        
                        // Предмет на расстоянии двух клеток
                        Position::H => {
                            if item_path_clear(player, 2) {
                                item_view::draw(&mut frame, item, 2, 12, middle_bottom);
                            }
                        }

// Предмет на расстоянии трёх клеток
Position::E => {
    if item_path_clear(player, 3) {
        item_view::draw(&mut frame, item, 3, 12, far_bottom);
    }
}

                        // Предмет в соседней клетке слева
                         Position::L => {
                            item_view::draw(&mut frame, item, 2, 3, 12);
                        }
                        
                        // Предмет в соседней клетке справа
                        Position::M => {
                            item_view::draw(&mut frame, item, 2, 22, 12);
                        }
                        
                        _ => {}
                    }
                }
                
                continue;
            }
        };

        // дверь выхода зелёная, обычные двери комнат обычного цвета
        // ИСПРАВЛЕНО: 07.12.26 красим только область двери
        // ИСПРАВЛЕНО: 09.12.26 запертый выход тоже зелёный
        // ИСПРАВЛЕНО: 09.12.26 разные объекты имеют разные цвета
        let (color_area, color) = match block {
            Block::Exit | Block::LockedExit => {
                (Some(exit::door_area(pos)), "92")
            }

            Block::LockedDoor => {
                (Some(exit::door_area(pos)), "91")
            }
            
            Block::PuzzleDoor(_) => {
                (Some(exit::door_area(pos)), "95")
            }
            
            Block::Chest(_) | Block::OpenChest => {
                (Some((7, 18, 8, 12)), "93")
            }
            
            _ => (None, "0"),
        };
        
        frame.overlay(template, color_area, color);

        // ДОБАВЛЕНО: 09.12.26 надписи непосредственно на стенах
        // ИСПРАВЛЕНО: 09.12.26 отдельный рисунок надписи
        // ИСПРАВЛЕНО: 10.12.26 надписи рисуются вместе со стенами
        if block == Block::Wall {
            if let Some(mark) = puzzle::wall_mark(
                player.level.number, block_x, block_y,
            ) {
                render_wall_mark(&mut frame, pos, mark);
            } else if pos == Position::K {
                if let Some(hint) = puzzle::wall_hint(
                    player.level.number, block_x, block_y,
                ) {
                    frame.write_wall_hint(hint);
                }
            }
        }
    }

    // ДОБАВЛЕНО: 10.12.26 предмет в текущей клетке игрока
    if let Some(item) = player.level.item_at(player.x, player.y) {
        item_view::draw(&mut frame, item, 0, 12, 12);
    }

    // ДОБАВЛЕНО: 14.12.26 отображение монстра перед игроком
    // ИСПРАВЛЕНО: 14.12.26 отображение монстров на разных расстояниях
    // ИСПРАВЛЕНО: 17.12.26 отображение монстров и Бони
    for distance in 1..=3 {
        let (x, y) = player.cell_at(distance, 0);
        if !item_path_clear(player, distance) {
            break;
        }
        
        if let Some(index) = player.level.monster_index(x, y) {
            let monster = &player.level.monsters[index];
            crate::monster::draw_monster(
                &mut frame,
                monster.kind,
                distance,
            );
            break;
        }

        // Боня видна только тогда, когда находится перед игроком
        if crate::bonya::is_at(player, x, y)
        && (!player.bonya.joined
            || !crate::bonya::danger_near(player))
            {
                crate::bonya::draw(
                    &mut frame,
                    player,
                    distance,
                );
                break;
            }
        }

    // ДОБАВЛЕНО: 14.12.26 отображение оружия от первого лица
    if let Some(weapon) = player.weapon() {
        item_view::draw_held_weapon(&mut frame, weapon);
    }

    // ДОБАВЛЕНО: 10.12.26 боковая панель игрового интерфейса
    frame.set_panel(hud::build_panel(player));

    print!("{}", frame);
}

// пункт 4.4 вывод карты подземелья
// ИСПРАВЛЕНО: 28.10.26 вынесено в отдельную функцию, чтобы main был короче
// ИСПРАВЛЕНО: 07.12.26 убрала накопление строки при выводе карты
// ИСПРАВЛЕНО: 17.12.26 оформление полной карты подземелья
pub fn print_map(player: &Player) {
    let map_width = player.level.width * 2 + 1;
    let legend_width = 34;
    let full_width = map_width + legend_width + 1;

    // Обозначения и цвета клеток карты
    let legend = [
        ("^ v < >", "96", "Игрок"),
        ("▒", "90", "Не исследовано"),
        ("#", "97", "Стена"),
        (".", "37", "Проход"),
        ("*", "93", "Предмет"),
        ("*", "92", "Ключ выхода"),
        ("+", "37", "Дверь"),
        ("/", "37", "Открытая дверь"),
        ("!", "91", "Запертая дверь"),
        ("C / c", "93", "Сундук / пустой"),
        ("M", "91", "Монстр"),
        ("D", "93", "Собака"),
        ("B", "93", "Боня"),
        ("X", "92", "Выход"),
        ("1-4", "95", "Двери головоломки"),
    ];

    let rows = player.level.height.max(legend.len() + 1);
    let top_padding = (rows - player.level.height) / 2;

    let map_border = "═".repeat(map_width);
    let legend_border = "═".repeat(legend_width);
    let full_border = "═".repeat(full_width);

    // Заголовок карты
    println!("\n╔{}╗", full_border);

    println!(
        "║\x1B[93m{:^width$}\x1B[0m║",
        "КАРТА ПОДЗЕМЕЛЬЯ",
        width = full_width
    );

    let title = format!(
        "УРОВЕНЬ {} – {}",
        player.level.number,
        player.level.name
    );

    println!("║{:^width$}║", title, width = full_width);
    println!("╠{}╦{}╣", map_border, legend_border);

    for line in 0..rows {
        print!("║ ");

        // Карта текущего уровня
        if line >= top_padding
            && line < top_padding + player.level.height
        {
            let row = player.level.height - 1
                - (line - top_padding);

            for col in 0..player.level.width {
                if col == player.x && row == player.y {
                    print!("\x1B[96m{}\x1B[0m ", player.symbol());
                } else if !player.seen[row][col] {
                    print!("\x1B[90m▒\x1B[0m ");
                } else if let Some(index) = player.level.monster_index(
                    col as isize, row as isize
                ) {
                    if player.level.monsters[index].kind
                    == crate::monster::MonsterKind::DisguisedImpostor
                    {
                        print!("\x1B[93mD\x1B[0m ");
                    } else {
                        print!("\x1B[91mM\x1B[0m ");
                    }
                } else if crate::bonya::is_at(player, col as isize, row as isize) {
                    print!("\x1B[93mB\x1B[0m ");
                } else if let Some(item) = player.level.item_at(col, row) {
                    match item {
                        Item::ExitKey(_) => print!("\x1B[92m*\x1B[0m "),
                        _ => print!("\x1B[93m*\x1B[0m "),
                    }
                } else {
                    match player.block_at(col as isize, row as isize) {
                        Block::Wall => print!("\x1B[97m#\x1B[0m "),
                        Block::Floor => print!("\x1B[37m.\x1B[0m "),
                        Block::Exit | Block::LockedExit => {
                            print!("\x1B[92mX\x1B[0m ");
                        }
                        Block::Door => print!("+ "),
                        Block::OpenDoor => print!("/ "),
                        Block::LockedDoor => print!("\x1B[91m!\x1B[0m "),
                        Block::Chest(_) => print!("\x1B[93mC\x1B[0m "),
                        Block::OpenChest => print!("\x1B[93mc\x1B[0m "),
                        Block::PuzzleDoor(number) => {
                            print!("\x1B[95m{}\x1B[0m ", number);
                        }
                    }
                }
            }
        } else {
            print!("{}", " ".repeat(player.level.width * 2));
        }

        print!("║");

        // Обозначения справа от карты
        if line == 0 {
            println!(
                " \x1B[93m{:^32}\x1B[0m ║",
                "ОБОЗНАЧЕНИЯ"
            );
        } else if let Some((symbol, color, label)) = legend.get(line - 1) {
            println!(
                " \x1B[{}m{:<7}\x1B[0m {:<24} ║",
                color, symbol, label
            );
        } else {
            println!("{}║", " ".repeat(legend_width));
        }
    }

    println!("╠{}╩{}╣", map_border, legend_border);

    // Координаты игрока внизу карты
    let coordinates = format!(
        "X = {} | Y = {} | {}",
        player.x,
        player.y,
        player.direction()
    );

    println!("║{:^width$}║", coordinates, width = full_width);
    println!("╚{}╝", full_border);
}

// пункт 4.1 координаты игрока
// ИСПРАВЛЕНО: 28.10.26 и тоже вынесено в отдельную функцию.
// ИСПРАВЛЕНО: 18.11.26 список "Блоки перед игроком" убран, так как теперь есть вид от 1 лица.
fn print_coordinates(player: &Player) {
    println!(
        "\nКоординаты: X = {}, Y = {}, направление = {}",
        player.x,
        player.y,
        player.direction()
    );
}

// Весь вывод за один ход. Порядок: 1) координаты, 2) стены и выход
// ИСПРАВЛЕНО: 18.11.26 карта больше не выводится каждый ход, только по команде M
pub fn show(player: &Player) {
    // ДОБАВЛЕНО: 01.12.26 номер и название текущего уровня
    println!("\nУРОВЕНЬ {} – {} ({}х{})", player.level.number,
        player.level.name, player.level.width, player.level.height);
    print_coordinates(player);

    // пункт 12 вид перед игроком (стены и выход из wall.rs и exit.rs)
    println!();
    render_view(player);
    // ДОБАВЛЕНО: 14.12.26 вывод журнала событий
    hud::print_events(player);
    
    // ДОБАВЛЕНО: 08.12.26 инвентарь виден после каждого хода
    // ИСПРАВЛЕНО: 10.12.26 инвентарь перенесён в боковую панель

    // ДОБАВЛЕНО: 08.12.26 подсказка о предмете в текущей клетке
    if let Some(item) = player.level.item_at(player.x, player.y) {
        hud::print_event_line(
            &format!("Вы нашли: {}. Нажмите E/У, чтобы подобрать.", item),
            "93",
        );
    }
    print_door_hint(player);
    // ДОБАВЛЕНО: 09.12.26 показываем надписи на стенах
    print_wall_hint(player);
    // ДОБАВЛЕНО: 17.12.26 подсказки от Бони
    if player.bonya.joined && crate::bonya::danger_near(player) {
        hud::print_event_line(
            "Боня насторожилась и тихо зарычала... Рядом опасность!",
            "93",
        )
    } else {
        if crate::bonya::in_front(player) {
            hud::print_event_line(
                "Перед вами Боня. Нажмите P/З, чтобы взаимодействовать.",
                "93",
            );
        }

    if player.bonya.joined && crate::bonya::key_near(player) {
        hud::print_event_line(
            "Боня принюхивается. Кажется, поблизости что-то есть.",
            "93",
        );
    }
}
    
    // Подсказка о монстре перед игроком
    // ИСПРАВЛЕНО: 16.12.26 подсказки для спокойного и злого призрака
    let (x, y) = player.cell_at(1, 0);
    if let Some(index) = player.level.monster_index(x, y) {
        let monster = &player.level.monsters[index];

        if monster.kind == crate::monster::MonsterKind::DisguisedImpostor {
            hud::print_event_line(
                "Перед вами собака. Она спокойно смотрит на вас.",
                "93",
            );
            
            hud::print_event_line(
                "Нажмите P/З, чтобы взаимодействовать.",
                "95",
            );
        } else if monster.kind == crate::monster::MonsterKind::Ghost {
            hud::print_event_line(
                "Перед вами призрачный страж. Он не проявляет агрессии.",
                "96",
            );
            
            hud::print_event_line(
                "Нажмите P/З, чтобы поговорить.",
                "95",
            );
        } else {
            hud::print_event_line(
                &format!("Перед вами {}! Здоровье: {} HP.", monster.name, monster.health),
                "91",
            );
            
            hud::print_event_line(
                "Нажмите F/А, чтобы атаковать.",
                "95",
            );
        }
    }
    hud::finish_events();
}


// ДОБАВЛЕНО: 09.12.26 надписи на стенах перед игроком
// ИСПРАВЛЕНО: 09.12.26 чтение оформленных надписей по команде P
// ИСПРАВЛЕНО: 10.12.26 подсказки о надписях сбоку
fn print_wall_hint(player: &Player) {
    // Координаты клетки прямо перед игроком
    let (x, y) = player.cell_at(1, 0);

    // Надписи могут находиться только на стенах
    if player.block_at(x, y) == Block::Wall {
        if let Some(hint) = puzzle::wall_hint(player.level.number, x, y) {
            if puzzle::wall_mark(player.level.number, x, y).is_some() {
                hud::print_event_line(
                   "На стене виднеется странная надпись.",
                    "91",
                );
                hud::print_event_line(
                    "Нажмите P/З, чтобы прочитать надпись.",
                    "95",
                );
            } else {
                hud::print_event_line(
                    "На стене выцарапана странная надпись:",
                    "95",
                );
                hud::print_event_line(hint, "91");
            }
        }
    }

    // Проверяем стену слева от игрока
    let (left_x, left_y) = player.cell_at(0, -1);

    if player.block_at(left_x, left_y) == Block::Wall {
        if puzzle::wall_mark(player.level.number, left_x, left_y).is_some() {
            hud::print_event_line(
                "Слева виднеются странные красные символы.",
                "91",
            );
            hud::print_event_line("Повернитесь налево (A/Ф).", "95");
        }
    }

    // Проверяем стену справа от игрока
    let (right_x, right_y) = player.cell_at(0, 1);

    if player.block_at(right_x, right_y) == Block::Wall {
        if puzzle::wall_mark(player.level.number, right_x, right_y).is_some() {
            hud::print_event_line(
                "Справа виднеются странные красные символы.",
                "91",
            );
            hud::print_event_line("Повернитесь направо (D/В).", "95");
        }
    }
}

// ДОБАВЛЕНО: 18.11.26 подсказки про двери, которые игрок нашёл рядом с собой
// ИСПРАВЛЕНО: 08.12.26 добавлены подсказки про сундуки
fn print_door_hint(player: &Player) {
    // Игрок стоит прямо в проёме открытой двери
    if player.block_at(player.x as isize, player.y as isize) == Block::OpenDoor {
        hud::print_event_line("Вы стоите в дверном проёме.", "0");
    }

    // Дверь прямо перед игроком
    match player.block_ahead() {
        Block::Door => hud::print_event_line(
            "Вы нашли дверь! Она закрыта. Нажмите O/Щ, чтобы открыть.",
            "95",
        ),

        // ДОБАВЛЕНО: 08.12.26 подсказка о запертой двери
        Block::LockedDoor => hud::print_event_line(
            "На двери висит замок. Вам понадобится ключ.",
            "93",
        ),

        Block::OpenDoor => hud::print_event_line(
            "Перед вами открытая дверь. Её можно закрыть командой C/С.",
            "95",
        ),

        // ДОБАВЛЕНО: 09.12.26 подсказки для двух состояний выхода
        Block::LockedExit => hud::print_event_line(
            "Зелёная дверь заперта. Найдите ключ и подсказки, затем нажмите O/Щ.",
            "92",
        ),

        Block::Exit => hud::print_event_line(
            "Выход открыт! Идите вперёд (W/Ц).",
            "92",
        ),

        // ДОБАВЛЕНО: 08.12.26 подсказки про сундуки
        Block::Chest(_) => hud::print_event_line(
            "Перед вами старый сундук. Нажмите O/Щ, чтобы открыть.",
            "93",
        ),

        Block::OpenChest => hud::print_event_line(
            "Перед вами открытый пустой сундук.",
            "95",
        ),

        // ДОБАВЛЕНО: 09.12.26 надписи на дверях головоломки
        Block::PuzzleDoor(number) => {
            hud::print_event_line("На двери выгравирована надпись:", "95");
            hud::print_event_line(puzzle::door_hint(number), "95");
            hud::print_event_line(
                "Нажмите O/Щ для выбора. Ошибка отнимет 1 HP.",
                "95",
            );
        }

        _ => {}
    }
}

// ДОБАВЛЕНО: 08.12.26 вывод содержимого инвентаря
pub fn print_inventory(player: &Player) {
    println!("\n========== ИНВЕНТАРЬ ==========");

    if player.inventory().is_empty() {
        println!("Инвентарь пуст.");
    } else {
        for (index, item) in player.inventory().iter().enumerate() {
            println!("{}. {}", index + 1, item);
        }
    }

    println!("===============================");
}

