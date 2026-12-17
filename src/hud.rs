use crate::block::Block;
use crate::player::{Player, MAX_HEALTH};
use crate::item_view;

// ДОБАВЛЕНО: 10.12.26 размеры боковой панели
const MAP_SIZE: usize = 7;
const PANEL_WIDTH: usize = 46;

// ДОБАВЛЕНО: 10.12.26 символ клетки на мини-карте
fn map_symbol(player: &Player, x: usize, y: usize) -> char {
    // Клетки за пределами карты
    if x >= player.level.width || y >= player.level.height {
        return ' ';
    }

    // Положение и направление игрока
    if x == player.x && y == player.y {
        return player.symbol();
    }

    // Неисследованные клетки остаются скрытыми
    if !player.seen[y][x] {
        return '▒';
    }

    // ДОБАВЛЕНО: 14.12.26 живые монстры на мини-карте
    // ИСПРАВЛЕНО: 17.12.26 отдельный символ мирной собаки
    if let Some(index) = player.level.monster_index(x as isize, y as isize) {
        if player.level.monsters[index].kind == crate::monster::MonsterKind::DisguisedImpostor {
            return 'D';
        }
        return 'M';
    }

    // ДОБАВЛЕНО: 17.12.26 Боня на мини-карте
    if crate::bonya::is_at(player, x as isize, y as isize) {
        return 'B';
    }

    // Предметы на полу
    if player.level.item_at(x, y).is_some() {
        return '*';
    }

    match player.block_at(x as isize, y as isize) {
        Block::Wall => '#',
        Block::Floor => '.',
        Block::Exit | Block::LockedExit => 'X',
        Block::Door => '+',
        Block::OpenDoor => '/',
        Block::LockedDoor => '!',
        Block::Chest(_) => 'C',
        Block::OpenChest => 'c',

        Block::PuzzleDoor(number) => match number {
            1 => '1',
            2 => '2',
            3 => '3',
            4 => '4',
            _ => '?',
        },
    }
}

// ДОБАВЛЕНО: 10.12.26 создание боковой панели
pub fn build_panel(player: &Player) -> Vec<String> {
    let mut panel = Vec::new();

    let border = "═".repeat(PANEL_WIDTH);

    panel.push(format!("╔{}╗", border));

    // ДОБАВЛЕНО: 14.12.26 отображение здоровья в виде сердечек
    let full_hearts = "\u{2764}\u{FE0E} ".repeat(player.health());
    let empty_hearts = "\u{2764}\u{FE0E} ".repeat(MAX_HEALTH - player.health());
    
    panel.push(format!(
        "║ ЗДОРОВЬЕ: \x1B[91m{}\x1B[90m{}\x1B[0m{}/{}{:22}║",
        full_hearts,
        empty_hearts,
        player.health(),
        MAX_HEALTH,
        ""
    ));

    panel.push(format!("╠{}╣", border));

    panel.push(format!(
        "║ {:<15} │ {:<26} ║",
        "МИНИ-КАРТА",
        "ИНВЕНТАРЬ"
    ));

    // Начальные координаты участка мини-карты
    let left = player.x.saturating_sub(3)
        .min(player.level.width.saturating_sub(MAP_SIZE));

    let bottom = player.y.saturating_sub(3)
        .min(player.level.height.saturating_sub(MAP_SIZE));

    let inventory = player.inventory();

    for row in 0..MAP_SIZE {
        let y = bottom + MAP_SIZE - 1 - row;

        let mut map_row = String::new();

        // Создаём одну строку мини-карты
        for col in 0..MAP_SIZE {
            let x = left + col;

            map_row.push(map_symbol(player, x, y));
            map_row.push(' ');
        }

        // Предмет инвентаря в этой строке
        let mut item_text = String::new();
        let mut color = "0";

        if row == 6 && inventory.len() > MAP_SIZE {
            item_text = format!("+ ещё {}", inventory.len() - 6);
        } else if let Some(item) = inventory.get(row) {
            item_text = format!("{}. {}", row + 1, item);
            color = item_view::item_color(*item);
        } else if row == 0 && inventory.is_empty() {
            item_text = String::from("[ Пусто ]");
        }

        panel.push(format!(
            "║ {:<15} │ \x1B[{}m{:<26}\x1B[0m ║",
            map_row, color, item_text
        ));
    }

    panel.push(format!("╠{}╣", border));

    // ИСПРАВЛЕНО: 14.12.26 место для оружия и компаньона
    // ДОБАВЛЕНО: 14.12.26 отображение экипированного оружия
    let weapon_text = match player.weapon() {
        Some(weapon) => format!(
            "ОРУЖИЕ: {} | Урон: {}",
            weapon, weapon.damage()
        ),
        None => String::from("ОРУЖИЕ: не в руках"),
    };
    
    panel.push(format!("║ {:<44} ║", weapon_text));
    panel.push(format!("╚{}╝", border));

    // ДОБАВЛЕНО: 14.12.26 отдельная рамка управления
    let controls_border = "═".repeat(24);

    let mut controls = vec![
    format!("╔{}╗", controls_border),
    format!("║ \x1B[93m{:^22}\x1B[0m ║", "УПРАВЛЕНИЕ"),
    ];
    
    // ИСПРАВЛЕНО: 14.12.26 добавлена команда атаки
    for (key, action) in [
        ("W/Ц S/Ы", "Вперёд/назад"),
        ("A/Ф D/В", "Повороты"),
        ("O/Щ", "Открыть"),
        ("C/С", "Закрыть"),
        ("E/У", "Подобрать"),
        ("P/З", "Читать/диалог"),
        ("M/Ь", "Карта"),
        ("U/Г", "Использовать"),
        ("H/Р", "Достать/убрать"),
        ("F/А", "Атаковать"),
        ("G/П", "Выбросить"),
        ] {
            if key.chars().count() > 3 {
                controls.push(format!(
                    "║ \x1B[93m{:<7}\x1B[0m - {:<12} ║",
                    key, action
                ));
            } else {
                controls.push(format!(
                    "║ \x1B[93m{:<3}\x1B[0m - {:<16} ║",
                    key, action
                ));
            }
        }
        controls.push(format!("╚{}╝", controls_border));
        // Соединяем строки двух панелей
        for (line, control) in panel.iter_mut().zip(controls.iter()) {
            line.push_str("    ");
            line.push_str(control);
        }
        panel
    }

    // ДОБАВЛЕНО: 14.12.26 журнал событий под игровыми окнами
pub fn print_events(player: &Player) {
    let border = "═".repeat(106);

    println!("╔{}╗", border);
    print_event_line("ЖУРНАЛ СОБЫТИЙ", "93");
    println!("╠{}╣", border);

    for row in 0..3 {
        if let Some((message, color)) = player.events().get(row) {
            print_event_line(message, color);
        } else {
            print_event_line("", "0");
        }
    }

    println!("╠{}╣", border);
    print_event_line("ПОДСКАЗКИ", "95");
}

// Вывод одной строки внутри журнала
pub fn print_event_line(message: &str, color: &str) {
    for line in message.split('\n') {
        println!("║ \x1B[{}m{:<104}\x1B[0m ║", color, line);
    }
}

// Нижняя граница журнала
pub fn finish_events() {
    println!("╚{}╝", "═".repeat(106));
}