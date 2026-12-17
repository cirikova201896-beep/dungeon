use crate::frame::Frame;
use crate::monster::MonsterKind;

// отдельный рисунок оборотня
fn draw_hound(frame: &mut Frame, distance: isize) {
    let picture: &[&str] = match distance {
        // Оборотень прямо перед игроком
        1 => &[
            "..........O...O.......",
            ".......OOOBO.OBO......",
            ".....OOBBBOBBBBO......",
            "...OOBBLLBBBBEBBOO....",
            "..OBLLLBBBBLLOTTBBO...",
            "..OBBLBBBBBOOOTTO.....",
            ".OBBOOBBBBBBOOOBBBO...",
            ".OBO..OBBBBBBO.OBBBO..",
            "OBBO...OBBOBBO..OBOBO.",
            "OTTO...OBB.OBBO.OTOTO.",
            ".......OBBO.OBBO......",
            ".......OTTO.OTTO......",
        ],

        // Оборотень на расстоянии двух клеток
        2 => &[
            "......O..O...",
            "...OOBBOBO...",
            "..OBBLBBEBOO.",
            ".OBLBBBOOTTO.",
            "OBBOOBBBOOBO.",
            "OTO..OBBO.OTO",
            ".....OTO.OTO.",
        ],

        // Оборотень на расстоянии трёх клеток
        3 => &["...O.O.", ".OBBEBO", "OBBBOTT", "T.B.B.T"],

        _ => return,
    };

    // Начальные координаты рисунка
    let (start_x, start_y) = match distance {
        1 => (2, 1),
        2 => (6, 4),
        _ => (9, 5),
    };

    // Рисуем оборотня по отдельным символам
    for (y, line) in picture.iter().enumerate() {
        for (x, pixel) in line.chars().enumerate() {
            let color = match pixel {
                'O' => "38;5;238", // Тёмный контур
                'B' => "38;5;103", // Серая шерсть
                'L' => "38;5;146", // Светлая шерсть
                'E' => "38;5;196", // Красный глаз
                'T' => "38;5;230", // Клыки и когти
                _ => continue,
            };

            frame.write_mark_at(start_x + x, start_y + y, "█", color);
        }
    }
}

// отдельный рисунок заражённого пса
fn draw_mutant(frame: &mut Frame, distance: isize) {
    let picture: &[&str] = match distance {
        // Пёс прямо перед игроком
        1 => &[
            ".......OO.OO.O........",
            ".....OOGGOGGOGOO......",
            "..OOOGGGGGLLGGBBO.....",
            ".OBTBTBTBBGGGGBBOOO...",
            ".OBTBTBTBBGGGBOOBGOO..",
            ".OBTBTBTBBGGBOBGGEGO..",
            ".OBBBTBBBBRBOOGGLLGGO.",
            ".OBBOOOOOBBRBOOGGBOOO.",
            ".OBO.OBO.OBBO..OROTTO.",
            ".OBO.OBO.OBOBO...OO...",
            ".OBO.OBO.OBOBO........",
            ".OBO.OBO.OBOBOO.......",
        ],

        // Пёс на расстоянии двух клеток
        2 => &[
            "....O.O......",
            "..OOGGGOO....",
            ".OBTBTGBOO...",
            ".OBTBBBOGEOO.",
            ".OBBBRBOGGGBO",
            ".OB..OBOOTTO.",
            ".OB..OB......",
            ".OBO.OBO.....",
        ],

        // Пёс на расстоянии трёх клеток
        3 => &["..OGO..", ".OTGBO.", "OBBOGEO", "OB.OBO."],

        _ => return,
    };

    // Начальные координаты рисунка
    let (start_x, start_y) = match distance {
        1 => (2, 1),
        2 => (6, 4),
        _ => (9, 5),
    };

    // Рисуем пса по отдельным символам
    for (y, line) in picture.iter().enumerate() {
        for (x, pixel) in line.chars().enumerate() {
            let color = match pixel {
                'O' => "38;5;238", // Тёмный контур
                'B' => "38;5;101", // Коричневая шерсть
                'G' => "38;5;107", // Зелёная кожа
                'L' => "38;5;150", // Светлая кожа
                'R' => "38;5;124", // Повреждения
                'T' => "38;5;180", // Рёбра и клыки
                'E' => "38;5;220", // Жёлтый глаз
                _ => continue,
            };

            frame.write_mark_at(start_x + x, start_y + y, "█", color);
        }
    }
}

// отдельный рисунок призрачного пса
fn draw_ghost(frame: &mut Frame, distance: isize, angry: bool) {
    let picture: &[&str] = match distance {
        // Призрачный пёс прямо перед игроком
        1 => &[
            "...........H....HH....",
            "..........HCH..HCH....",
            "..........HCLHHHCL....",
            ".........HCCLHHHHH....",
            "........HCCBHKLHHH....",
            ".......HCCCBLHHHHKK...",
            ".....HHCCCCBCLLLCCC...",
            "..H.HLCCCCCBCCCCCC....",
            "..LHLCCCCCCBCLL.CC....",
            "..LCCCCLCLCBCLL.CC....",
            "...LCCLHHCLLCLL.HC....",
            "..HLLHHHHHH.HHH.HHH...",
        ],

        // Призрачный пёс на расстоянии двух клеток
        2 => &[
            ".......H..H..",
            "......HCHHCH.",
            ".....HCCLHH..",
            "....HCCBHKHK.",
            "...HCCCBLCCC.",
            ".HLCCCCBLC...",
            ".LCCLCC.LC...",
            ".HHHHHH.HH...",
        ],

        // Призрачный пёс на расстоянии трёх клеток
        3 => &["...H.H.", "..HCKH.", ".HCCCC.", "HHL.HH."],

        _ => return,
    };

    // Начальные координаты рисунка
    let (start_x, start_y) = match distance {
        1 => (2, 1),
        2 => (6, 4),
        _ => (9, 5),
    };

    // Рисуем призрачного пса по отдельным символам
    for (y, line) in picture.iter().enumerate() {
        for (x, pixel) in line.chars().enumerate() {
            // цвет призрака зависит от его состояния
            let color = if angry {
                match pixel {
                    'B' => "38;5;52",  // Тёмно-красные тени
                    'C' => "38;5;124", // Кроваво-красная шерсть
                    'L' => "38;5;196", // Ярко-красная шерсть
                    'H' => "38;5;210", // Светящиеся красные края
                    'K' => "38;5;234", // Глаза и нос
                    _ => continue,
                }
            } else {
                match pixel {
                    'B' => "38;5;32",  // Синие тени
                    'C' => "38;5;45",  // Голубая шерсть
                    'L' => "38;5;123", // Светло-голубая шерсть
                    'H' => "38;5;195", // Светящиеся края
                    'K' => "38;5;234", // Глаза и нос
                    _ => continue,
                }
            };

            frame.write_mark_at(start_x + x, start_y + y, "█", color);
        }
    }
}

// рисунок Имитатора пятого уровня
fn draw_impostor(frame: &mut Frame, distance: isize) {
    let picture: &[&str] = match distance {
        1 => &[
            "..R...R........R...R..",
            ".RAR.RAR......RAR.RAR.",
            "..RAAARR......RRAAAR..",
            "....RAAAARRRRAAAAR....",
            "....RDDABBBBADDR......",
            "...RDDDBEBBEBBDDDR....",
            "..RDDDDDBTTBDDDDDDR...",
            "..RSDDDDTTTTDDDDSDR...",
            ".RSDDBDDDDDDDDBDDSDR..",
            "RDBBDR..RDDDDR..RDBBR.",
            "RDBBR...RDDDDR...RBBR.",
            "RCTCR...RTTRTR...RTCR.",
        ],

        2 => &[
            ".R.R.....R.R.",
            "RARAR...RARAR",
            "..RAABBAAR...",
            "..RDBEEBDR...",
            ".RDDDTTDDDR..",
            "RSBDDDDDDBSR.",
            "RBBR.RDR.RBBR",
            "RTCR.RTR.RCTR",
        ],

        3 => &["R.R.R.R", "RAABAAR", "RDEEDDR", "T.D.D.T"],

        _ => return,
    };

    let (start_x, start_y) = match distance {
        1 => (2, 1),
        2 => (6, 4),
        _ => (9, 5),
    };

    for (y, line) in picture.iter().enumerate() {
        for (x, pixel) in line.chars().enumerate() {
            let color = match pixel {
                'R' => "38;2;155;35;51",   // Красный контур
                'A' => "38;2;120;105;79",  // Рога
                'B' => "38;2;162;152;122", // Костяная морда
                'D' => "38;2;57;48;58",    // Тёмная шерсть
                'O' => "38;2;35;28;37",    // Тени
                'E' => "38;2;255;23;44",   // Красные глаза
                'T' => "38;2;212;199;166", // Зубы
                'C' => "38;2;121;101;117", // Когти
                'S' => "38;2;65;85;112",   // Синие оттенки
                _ => continue,
            };

            frame.write_mark_at(start_x + x, start_y + y, "█", color);
        }
    }
}

// Подражатель в облике овчарки
fn draw_disguised_impostor(frame: &mut Frame, distance: isize) {
    let picture: &[&str] = match distance {
        1 => &[
            ".....O.........O......",
            "....OAO.......OAO.....",
            "....OAOO.....OOAO.....",
            "....OAAOOBBBOOAAO.....",
            ".....ODDBLLLBDDO......",
            "....ODDKBLLBKDDO......",
            "....ODDBBLLLBDDO......",
            ".....OBLLKKKLLBO......",
            "......OBLDDLBO........",
            ".....ODBLLLLBDO.......",
            ".....OBBLLLLBBO.......",
            ".....OLLO..OLLO.......",
        ],

        2 => &[
            "...O.....O...",
            "..OAO...OAO..",
            "..ODDBBBDDO..",
            "..ODKBLBKDO..",
            "...OBLKLBO...",
            "...ODLLLDO...",
            "...OBLLLBO...",
            "...OL..LO....",
        ],

        3 => &[".O...O.", ".OBBBO.", ".DKBKD.", "..LKL..", "..L.L.."],

        _ => return,
    };

    let (start_x, start_y) = match distance {
        1 => (2, 1),
        2 => (6, 4),
        _ => (9, 5),
    };

    for (y, line) in picture.iter().enumerate() {
        for (x, pixel) in line.chars().enumerate() {
            let color = match pixel {
                'O' => "38;2;74;65;64",    // Контур
                'A' => "38;2;168;125;92",  // Уши
                'D' => "38;2;81;68;59",    // Тёмная шерсть
                'B' => "38;2;188;138;85",  // Рыжая шерсть
                'L' => "38;2;220;194;154", // Светлая шерсть
                'K' => "38;2;23;23;25",    // Глаза и нос
                _ => continue,
            };

            frame.write_mark_at(start_x + x, start_y + y, "█", color);
        }
    }
}

// Выбор рисунка в зависимости от вида монстра
pub fn draw_monster(frame: &mut Frame, kind: MonsterKind, distance: isize) {
    match kind {
        MonsterKind::Shadow => draw_shadow(frame, distance),
        MonsterKind::Hound => draw_hound(frame, distance),
        MonsterKind::Mutant => draw_mutant(frame, distance),
        MonsterKind::Ghost => draw_ghost(frame, distance, false),
        MonsterKind::AngryGhost => draw_ghost(frame, distance, true),
        MonsterKind::DisguisedImpostor => draw_disguised_impostor(frame, distance),
        MonsterKind::Impostor => draw_impostor(frame, distance),
    }
}

// Рисунок тени в зависимости от расстояния
fn draw_shadow(frame: &mut Frame, distance: isize) {
    let picture: &[&str] = match distance {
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
        2 => &[
            "..111..", ".12121.", ".11111.", "..111..", ".11111.", "1111111",
        ],
        3 => &[".1.", "121", "111"],
        _ => return,
    };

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

            frame.write_mark_at(start_x + x, start_y + y, symbol, color);
        }
    }
}
