// ИЗМЕНЕНО: 07.12.26 вынесла кадр в отдельный файл
// размеры кадра 
const FRAME_WIDTH: usize = 26;
const FRAME_HEIGHT: usize = 14;

// пункт 12: кадр, который показывает стены и дверь перед игроком.
pub struct Frame {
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
    pub fn new() -> Self {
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
    pub fn overlay(&mut self, template: &str, exit: bool) {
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
    pub fn print(&self) {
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
