use crate::frame::Frame;

// ДОБАВЛЕНО: 14.12.26 характеристики монстра
pub struct Monster {
    pub name: &'static str,
    pub x: usize,
    pub y: usize,
    pub health: usize,
    pub damage: usize,
}

// ИСПРАВЛЕНО: 14.12.26 размер монстра зависит от расстояния
pub fn draw_shadow(frame: &mut Frame, distance: isize) {
    let picture: &[&str] = match distance {
        // Монстр прямо перед игроком
        1 => &[
            "..11111.....",
            ".1111111....",
            ".1211211....",
            "..1111111...",
            "..1111111...",
            ".111111111..",
            "11111111111.",
            "111111111111",
            ".3333333333.",
        ],

        // Монстр на расстоянии двух клеток
        2 => &[
            "..111..",
            ".12121.",
            ".11111.",
            "..111..",
            ".11111.",
            "1111111",
        ],

        // Монстр на расстоянии трёх клеток
        3 => &[
            ".1.",
            "121",
            "111",
        ],

        _ => return,
    };

    // Начальные координаты рисунка внутри кадра
    let (start_x, start_y) = match distance {
        1 => (6, 3),
        2 => (9, 4),
        _ => (11, 5),
    };

    for (y, line) in picture.iter().enumerate() {
        for (x, pixel) in line.chars().enumerate() {
            let (symbol, color) = match pixel {
                '1' => ("█", "90"),
                '2' => ("█", "97"),
                '3' => ("▓", "90"),
                _ => continue,
            };

            frame.write_mark_at(
                start_x + x,
                start_y + y,
                symbol,
                color,
            );
        }
    }
}