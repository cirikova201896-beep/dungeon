use crate::frame::Frame;

// ДОБАВЛЕНО: 14.12.26 характеристики монстра
pub struct Monster {
    pub name: &'static str,
    pub x: usize,
    pub y: usize,
    pub health: usize,
    pub damage: usize,
}

// ДОБАВЛЕНО: 14.12.26 пиксельный рисунок первого монстра
pub fn draw_shadow(frame: &mut Frame) {
    let picture = [
        "..11111.....",
        ".1111111....",
        ".1211211....",
        "..1111111...",
        "..1111111...",
        ".111111111..",
        "11111111111.",
        "111111111111",
        ".3333333333.",
    ];

    for (y, line) in picture.iter().enumerate() {
        for (x, pixel) in line.chars().enumerate() {
            let (symbol, color) = match pixel {
                '1' => ("█", "90"),
                '2' => ("█", "97"),
                '3' => ("▓", "90"),
                _ => continue,
            };

            frame.write_mark_at(6 + x, 3 + y, symbol, color);
        }
    }
}