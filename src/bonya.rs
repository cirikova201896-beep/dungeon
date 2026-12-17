use crate::player::Player;
use crate::frame::Frame;
use crate::item::Item;
use crate::block::Block;
use crate::monster::{self, MonsterKind};
use std::io;

// ДОБАВЛЕНО: 17.12.26 Боня — дружелюбный спутник игрока

pub struct Bonya {
    pub joined: bool,
    pub position: Option<(isize, isize)>,
    pub sitting: bool,
    pet_count: usize,
}

impl Bonya {
    pub fn new() -> Self {
        Self {
            joined: false,
            position: None,
            sitting: true,
            pet_count: 0,
        }
    }
}

// ДОБАВЛЕНО: 17.12.26 расположение Бони
pub fn is_at(player: &Player, x: isize, y: isize) -> bool {
    if !matches!(
        player.block_at(x, y),
        Block::Floor | Block::OpenDoor
    ) {
        return false;
    }

    if player.bonya.joined {
        player.bonya.position == Some((x, y))
    } else {
        player.level.number == 2 && x == 9 && y == 8
    }
}

// Проверяем, находится ли Боня перед игроком
pub fn in_front(player: &Player) -> bool {
    let (x, y) = player.cell_at(1, 0);
    is_at(player, x, y)
        && player.level.monster_index(x, y).is_none()
}

// Боня чувствует опасность поблизости
pub fn danger_near(player: &Player) -> bool {
    player.level.monsters.iter().any(|enemy| {
        enemy.health > 0
            && !matches!(
                enemy.kind,
                MonsterKind::Ghost
                    | MonsterKind::DisguisedImpostor
            )
            && monster::chase_step(
                &player.level,
                enemy,
                (player.x, player.y),
                4,
            ).is_some()
    })
}

// Боня замечает ключ поблизости
pub fn key_near(player: &Player) -> bool {
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let x = player.x as isize + dx;
        let y = player.y as isize + dy;

        if player.block_at(x, y) == Block::Floor
            && matches!(
                player.level.item_at(x as usize, y as usize),
                Some(Item::ExitKey(_))
            )
        {
            return true;
        }
    }

    false
}

// ДОБАВЛЕНО: 17.12.26 взаимодействие с Боней
pub fn interact(player: &mut Player) -> bool {
    if !in_front(player) {
        return false;
    }

    if danger_near(player) {
        player.add_event(
            "Боня насторожилась. Сейчас не время.",
            "93",
        );
        return true;
    }

    println!("\n╔{}╗", "═".repeat(72));
    println!(
        "║\x1B[93m{:^72}\x1B[0m║",
        "Б О Н Я"
    );
    println!("╠{}╣", "═".repeat(72));

    if player.bonya.joined {
        println!(
            "║ {:<70} ║",
            "Боня смотрит на вас и виляет хвостиком."
        );
        println!("╠{}╣", "═".repeat(72));
        println!("║ {:<70} ║", "1. Погладить Боню");
        println!("║ {:<70} ║", "2. Дать косточку");
        println!("║ {:<70} ║", "3. Продолжить путь");
    } else {
        println!(
            "║ {:<70} ║",
            "Перед вами сидит маленький йоркширский терьер."
        );
        println!(
            "║ {:<70} ║",
            "На её голове красный бантик."
        );
        println!(
            "║ {:<70} ║",
            "Она осторожно смотрит на вас."
        );
        println!("╠{}╣", "═".repeat(72));
        println!("║ {:<70} ║", "1. Дать косточку");
        println!("║ {:<70} ║", "2. Оставить её в покое");
    }

    println!("╚{}╝", "═".repeat(72));
    println!("Ваш выбор:");

    let mut choice = String::new();

    if io::stdin().read_line(&mut choice)
        .expect("Ошибка ввода") == 0
    {
        return true;
    }

    if player.bonya.joined {
        match choice.trim() {
            "1" => {
                let reactions = [
                    "Боня довольно виляет хвостиком.",
                    "Боня прижимается к вашей руке.",
                    "Боня облизывает вашу руку.",
                    "Боня радостно перебирает лапками.",
                ];

                let index = player.bonya.pet_count % reactions.len();
                player.bonya.pet_count += 1;
                player.bonya.sitting = true;

                player.add_event(reactions[index], "93");
            }
            "2" => {
                if player.take_bone() {
                    player.add_event(
                        "Боня с удовольствием берёт косточку!",
                        "93",
                    );
                } else {
                    player.add_event("У вас нет косточки.", "93");
                }
            }
            "3" => {}
            _ => player.add_event("Неизвестный выбор.", "93"),
        }
    } else {
        match choice.trim() {
            "1" => {
                if player.take_bone() {
                    player.bonya.joined = true;
                    player.bonya.position = Some((9, 8));

                    player.add_event(
                        "Боня доверяет вам!",
                        "92",
                    );
                    player.add_event(
                        "Теперь она будет следовать за вами.",
                        "93",
                    );
                } else {
                    player.add_event(
                        "У вас нет косточки.",
                        "93",
                    );
                }
            }
            "2" => {}
            _ => player.add_event("Неизвестный выбор.", "93"),
        }
    }

    true
}

// ДОБАВЛЕНО: 17.12.26 цветные рисунки Бони
pub fn draw(frame: &mut Frame, player: &Player, distance: isize) {
    let picture: &[&str] = if distance >= 3 {
        &[
        "TRT..",
        "GKGSS",
        "L.L.L",
        ]
    } else if distance == 2 {
        &[
        ".T.R.T...",
        ".TGGGT...",
        "..GKG.SSO",
        "..WWSSSS.",
        "..L.L.L..",
        ]
    } else if player.bonya.sitting {
        &[
        ".OT..LLL..TO.",
        ".OTGGRHRGGTO.",
        "..OGKGGGKGO..",
        "..OTWWKWWTO..",
        "...OWDDDWO...",
        "...OSWWWSO...",
        "..OLLL.LLLO..",
        ]
} else {
    &[
        ".OT.LLL.TO.......",
        ".OTGRHRGTO......O",
        "..OGKGKGO......OS",
        "..OTWKWTO.....OSO",
        "...OTDDOOSSSSSSO.",
        "....OWWWSSMMSSO..",
        "....OLL.OLL.OLL..",
    ]
};

    let start_x = (26 - picture[0].len()) / 2;
    let start_y = 13 - picture.len();

    for (y, line) in picture.iter().enumerate() {
        for (x, pixel) in line.chars().enumerate() {
            let color = match pixel {
                'O' => "38;2;73;54;44",
                'T' => "38;2;165;117;72",
                'A' => "38;2;195;141;119",
                'G' => "38;2;215;172;118",
                'L' => "38;2;245;218;176",
                'W' => "38;2;233;209;172",
                'S' => "38;2;164;161;154",
                'M' => "38;2;119;122;123",
                'K' => "38;2;22;23;25",
                'D' => "38;2;112;69;45",
                'R' => "38;2;237;25;45",
                'H' => "38;2;255;82;96",
                _ => continue,
            };

            frame.write_mark_at(
                start_x + x,
                start_y + y,
                "█",
                color,
            );
        }
    }
}