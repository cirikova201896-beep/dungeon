use crate::frame::Frame;
use crate::item::Item;

// ДОБАВЛЕНО: 10.12.26 рисунки предметов с учётом расстояния
fn get_picture(item: Item, distance: usize) -> [&'static str; 4] {
    match item {
        // Ржавый ключ
        Item::Key => match distance {
            0 => [
                "",
                " ╭──╮",
                "│ ○ ├━━━━━━┓",
                " ╰──╯   ┻━┻┛",
            ],
            1 => [
                "",
                " ╭─╮",
                "│○├━━━━┳┓",
                " ╰─╯   ┻┛",
            ],
            2 => ["", "", "", "○━━┓"],
            _ => ["", "", "", "o-"],
        },

        // Специальный ключ выхода
        Item::ExitKey(_) => match distance {
            0 => [
                "",
                " ╭─◆╮",
                "│ ◇ ├━━━━━━┓",
                " ╰──╯   ┻━┻┛",
            ],
            1 => [
                "",
                " ╭◆╮",
                "│◇├━━━━┳┓",
                " ╰─╯   ┻┛",
            ],
            2 => ["", "", "", "◇━━┓"],
            _ => ["", "", "", "◇-"],
        },

        // Косточка
        Item::Bone => match distance {
            0 => [
                " ╭─╮     ╭─╮",
                "╭╯ ╰━━━━━╯ ╰╮",
                "╰╮ ╭━━━━━╮ ╭╯",
                " ╰─╯     ╰─╯",
            ],
            1 => [
                "",
                "╭╮     ╭╮",
                "╰╋━━━━━╋╯",
                "╰╯     ╰╯",
            ],
            2 => ["", "", "", " o━o"],
            _ => ["", "", "", " ∞"],
        },

        // ИСПРАВЛЕНО: 14.12.26 объёмный рисунок аптечки
        Item::Medkit => match distance {
            0 => [
            "  ╭────────╮",
            " ╱________╱│",
            " │   ✚    ││",
            " ╰────────╯╱",
            ],
            
            1 => [
            "",
            " ╭──────╮",
            "╱__✚___╱│",
            "╰──────╯╱",
            ],
            
            2 => ["", "", "", "[ ✚ ]"],
            _ => ["", "", "", " ✚"],
        },

        // Старая записка
        Item::Note(_) => match distance {
            0 => [
                "   _________",
                "  ╱ ────── ╱",
                " ╱ ────── ╱",
                "╰────────╯",
            ],
            1 => [
                "",
                "  _______",
                " ╱ ──── ╱",
                "╰──────╯",
            ],
            2 => ["", "", "", "  ▱"],
            _ => ["", "", "", " ▫"],
        },
    }
}

// ДОБАВЛЕНО: 10.12.26 цвет зависит от типа предмета
pub fn item_color(item: Item) -> &'static str {
    match item {
        Item::Key => "93",
        Item::ExitKey(_) => "92",
        Item::Bone => "37",
        Item::Medkit => "97",
        Item::Note(_) => "33",
    }
}

// ДОБАВЛЕНО: 10.12.26 отрисовка предмета внутри кадра
pub fn draw(
    frame: &mut Frame,
    item: Item,
    distance: usize,
    center: usize,
    bottom: usize,
) {
    let picture = get_picture(item, distance);
    let color = item_color(item);

    // Ширина рисунка зависит от расстояния
    let width = match distance {
        0 => 13,
        1 => 9,
        2 => 5,
        _ => 3,
    };

    // Определяем начало рисунка
    let x = center - width / 2;
    let y = bottom - 3;

    // Рисуем предмет построчно
    for (index, line) in picture.iter().enumerate() {
        frame.write_mark_at(x, y + index, line, color);
    }

    // Красный крест на бинте
    if item == Item::Medkit {
        let (cross_x, cross_y) = match distance {
            0 => (5, 2),
            1 => (3, 2),
            2 => (2, 3),
            _ => (1, 3),
        };

        frame.write_mark_at(x + cross_x, y + cross_y, "✚", "91");
    }
}