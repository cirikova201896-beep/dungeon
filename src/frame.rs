use std::fmt;

// ИЗМЕНЕНО: 07.12.26 вынесла кадр в отдельный файл
// размеры кадра
const FRAME_WIDTH: usize = 26;
const FRAME_HEIGHT: usize = 14;

// пункт 12: кадр, который показывает стены и дверь перед игроком.
pub struct Frame {
    pixels: [[char; FRAME_WIDTH]; FRAME_HEIGHT],
    // ДОБАВЛЕНО: 18.11.26 какие символы кадра выводить зелёным (дверь выхода)
        colors: [[Option<&'static str>; FRAME_WIDTH]; FRAME_HEIGHT],// ИСПРАВЛЕНО: 09.12.26 каждый символ кадра может иметь свой цвет
        panel: Vec<String>,// ДОБАВЛЕНО: 10.12.26 боковая панель игрового интерфейса
}

// ДОБАВЛЕНО: 18.11.26 часть шаблона двери (рамка, ручка, низ), а не стена вокруг неё.
// Нужна, чтобы покрасить только дверь, а не весь блок.
// !!! ОТ ПРЕПОДА: функция не должна зависить от символов картинки, надо проверять дверь/не дверь через карту и сравнение блоков
// ИСПРАВЛЕНО: 07.12.26 убрала is_door_symbol, цвет теперь зависит от типа блока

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
            colors: [[None; FRAME_WIDTH]; FRAME_HEIGHT],
            panel: Vec::new(),
        }
    }

    // ДОБАВЛЕНО: 10.12.26 установка боковой панели
    pub fn set_panel(&mut self, panel: Vec<String>) {
        self.panel = panel;
    }

    // шаблон поверх кадра
    // ИСПРАВЛЕНО: 18.11.26 дверь выхода рисуем зелёной
    // ИСПРАВЛЕНО: 07.12.26 цвет задаётся для области двери
    // ИСПРАВЛЕНО: 09.12.26 поддержка разных цветов
    pub fn overlay(
        &mut self,
        template: &str,
        color_area: Option<(usize, usize, usize, usize)>,
        color: &'static str,
    ) {
        for (y, line) in template.lines().enumerate() {
            if y >= FRAME_HEIGHT {
                break;
            }
            // ИСПРАВЛЕНО: 07.12.26 убрала лишний Vec<char>
            for (x, symbol) in line.chars().enumerate() {
                if x >= FRAME_WIDTH {
                    break;
                }
                
                if symbol != '`' {
                    self.pixels[y][x] = symbol;

                    // цвет задаём заново, чтобы ближняя стена закрашивала дальнюю дверь
                    // ИСПРАВЛЕНО: 07.12.26 цвет зависит от типа блока и области двери
                    // ИСПРАВЛЕНО: 09.12.26 сохраняем код цвета символа
                    self.colors[y][x] = match color_area {
                        Some((left, right, top, bottom)) => {
                            if x >= left && x <= right
                            && y >= top && y <= bottom
                            {
                                Some(color)
                            } else {
                                None
                            }
                        }
                        None => None,
                    };
                }
            }
        }
    }

    // ДОБАВЛЕНО: 09.12.26 вывод надписей внутри рисунка стены
    pub fn write_wall_hint(&mut self, hint: &str) {
        // Начальные координаты текста внутри стены
        let mut x = 5;
        let mut y = 3;

        // Разделяем надпись на отдельные слова
        for word in hint.split_whitespace() {
            let width = word.chars().count();

            // Слишком длинное слово не поместится на стене
            if width > 16 {
                continue;
            }

            // Если слово не помещается, переходим на новую строку
            if x + width > 21 {
                x = 5;
                y += 1;
            }
            
            // Не выходим за нижнюю границу стены
            if y > 9 {
                break;
            }
            
            // Записываем символы надписи в кадр
            for symbol in word.chars() {
                self.pixels[y][x] = symbol;
                self.colors[y][x] = Some("91");
                x += 1;
            }

            // Оставляем пробел между словами
            // Оставляем пробел между словами
            x += 1;
        }
    }

    // ДОБАВЛЕНО: 10.12.26 рисование символов в выбранном месте кадра
    pub fn write_mark_at(
        &mut self,
        x: usize,
        y: usize,
        mark: &str,
        color: &'static str,
    ) {
        // Не рисуем поверх верхней и нижней границ кадра
        if y == 0 || y >= FRAME_HEIGHT - 1 {
            return;
        }

        for (index, symbol) in mark.chars().enumerate() {
            let column = x + index;

            // Не рисуем поверх боковых границ кадра
            if column == 0 || column >= FRAME_WIDTH - 1 {
                break;
            }
            self.pixels[y][column] = symbol;
            self.colors[y][column] = Some(color);
        }
    }

    // ДОБАВЛЕНО: 09.12.26 рисунок надписи внутри стены
    pub fn write_wall_mark(&mut self, mark: [&str; 7]) {
        for (y, line) in mark.iter().enumerate() {
            for (x, symbol) in line.chars().enumerate() {
                // Не выходим за ширину стены
                if x >= 16 {
                    break;
                }

                self.pixels[y + 3][x + 5] = symbol;
                self.colors[y + 3][x + 5] = Some("91");
            }
        }
    }
}

// Вывод кадра на экран
// ИСПРАВЛЕНО: 18.11.26 зелёные символы выводятся через цветной код ANSI (92 - ярко-зелёный)
// ОТ ПРЕПОДА: Лучше использовать стандартный трейт
// ОТ ПРЕПОДА: почему не использовать просто print вместо накопления в line?
// ИСПРАВЛЕНО: 07.12.26 использую трейт Display и не накапливаю строку
impl fmt::Display for Frame {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for y in 0..FRAME_HEIGHT {
            for x in 0..FRAME_WIDTH {
                // ИСПРАВЛЕНО: 09.12.26 вывод символов с разными цветами
                if let Some(color) = self.colors[y][x] {
                    write!(f, "\x1B[{}m{}\x1B[0m", color, self.pixels[y][x])?;
                } else {
                    write!(f, "{}", self.pixels[y][x])?;
                }
            }

            // ДОБАВЛЕНО: 10.12.26 вывод панели справа от кадра
            if let Some(line) = self.panel.get(y) {
                write!(f, "    {}", line)?;
            }

            writeln!(f)?;
        }
        Ok(())
    }
}