use crate::player::Player;
use crate::{item, monster};
use std::io;
// разговор с призрачным стражем
pub fn talk_to_ghost(player: &mut Player) -> bool {
    let (x, y) = player.cell_at(1, 0);

    // Ищем монстра перед игроком
    let index = match player.level.monster_index(x, y) {
        Some(index) => index,
        None => return false,
    };

    // Разозлённый призрак больше не разговаривает
    if player.level.monsters[index].kind == monster::MonsterKind::AngryGhost {
        player.add_event("Страж больше не желает говорить.", "91");
        return true;
    }

    // Проверяем, что перед игроком именно призрак
    if player.level.monsters[index].kind != monster::MonsterKind::Ghost {
        return false;
    }

    // Выводим диалог в рамочке
    println!("\n╔{}╗", "═".repeat(72));
    println!("║ \x1B[96m{:^70}\x1B[0m ║", "ПРИЗРАЧНЫЙ СТРАЖ");
    println!("╠{}╣", "═".repeat(72));

    for line in [
        "Представь, что ты идёшь по тёмному коридору.",
        "Вдруг за спиной раздаются шаги...",
        "Что ты сделаешь?",
    ] {
        println!("║ {:<70} ║", line);
    }
    // разделение вариантов ответа
    println!("╠{}╦{}╣", "═".repeat(35), "═".repeat(36));
    println!(
        "║ {:<33} ║ {:<34} ║",
        "1. Обернусь, чтобы узнать,", "2. Продолжу идти,"
    );
    println!(
        "║ {:<33} ║ {:<34} ║",
        "   кто идёт за мной.", "   не оборачиваясь."
    );

    println!("╚{}╩{}╝", "═".repeat(35), "═".repeat(36));
    println!("Ваш ответ (1 или 2):");

    let mut answer = String::new();
    if io::stdin().read_line(&mut answer).expect("Ошибка ввода") == 0 {
        return true;
    }

    // Реакция призрака на ответ игрока
    match answer.trim() {
        "1" => {
            player.level.monsters[index].kind = monster::MonsterKind::AngryGhost;
            player.level.monsters[index].chasing = true;

            let damage = player.level.monsters[index].damage.min(player.health());
            player.take_damage(damage);

            player.add_event("Они все оборачивались... И никто не вернулся.", "91");
            player.add_event("Призрачный страж стал враждебным!", "91");
            player.add_event(&format!("Страж атакует! Вы потеряли {} HP.", damage), "91");
        }

        "2" => {
            player.level.monsters[index].health = 0;

            player.add_event("Страж: Ты умеешь слушать мёртвых...", "96");
            player.add_event("Не спускайся глубже без проклятого меча!", "96");
            player.add_event("Призрачный страж растворился в воздухе.", "92");
        }

        _ => {
            player.add_event("Нужно выбрать 1 или 2. Попробуйте снова.", "93");
        }
    }

    true
}

// три встречи с Подражателем
pub fn talk_to_impostor(player: &mut Player) -> bool {
    let (x, y) = player.cell_at(1, 0);

    let index = match player.level.monster_index(x, y) {
        Some(index) => index,
        None => return false,
    };

    if player.level.monsters[index].kind != monster::MonsterKind::DisguisedImpostor {
        return false;
    }

    // Определяем встречу по координатам собаки
    let stage = match (x, y) {
        (3, 25) => 1,
        (11, 11) => 2,
        (15, 2) => 3,
        _ => return false,
    };

    let has_bone = player
        .inventory()
        .iter()
        .any(|item| matches!(item, item::Item::Bone));

    let (description, first_answer, second_answer) = match stage {
        1 => (
            [
                "У двери сидит овчарка.",
                "Заметив вас, она поднимает голову.",
                "Кажется, она не боится людей.",
            ],
            "1. Позвать собаку",
            "2. Подойти ближе",
        ),

        2 => (
            [
                "В коридоре снова сидит та же овчарка.",
                "Она сразу поворачивает голову в вашу сторону.",
                "За всё это время она ни разу не издала звука.",
            ],
            if has_bone {
                "1. Предложить косточку"
            } else {
                "1. Позвать собаку"
            },
            "2. Осмотреть собаку",
        ),

        _ => (
            [
                "Перед выходом сидит знакомая овчарка.",
                "На этот раз она не приближается к вам.",
                "Она не отводит от вас взгляда.",
            ],
            "1. Попросить её отойти",
            "2. Присмотреться",
        ),
    };

    // Оформление диалога
    println!("\n╔{}╗", "═".repeat(72));
    println!("║ \x1B[93m{:^70}\x1B[0m ║", "СОБАКА");
    println!("╠{}╣", "═".repeat(72));

    for line in description {
        println!("║ {:<70} ║", line);
    }

    println!("╠{}╦{}╣", "═".repeat(35), "═".repeat(36));

    println!("║ {:<33} ║ {:<34} ║", first_answer, second_answer);

    println!("╚{}╩{}╝", "═".repeat(35), "═".repeat(36));
    println!("Ваш выбор (1 или 2):");

    let mut answer = String::new();

    if io::stdin().read_line(&mut answer).expect("Ошибка ввода") == 0 {
        return true;
    }

    // Реакция собаки на выбор игрока
    let response = match (stage, answer.trim()) {
        (1, "1") => "Собака подходит к вам.",
        (1, "2") => "Собака спокойно наблюдает за вами.",

        (2, "1") if has_bone => "Собака не обращает внимания на косточку.",
        (2, "1") => "Собака поворачивает голову, но не лает.",
        (2, "2") => "Собака продолжает смотреть вам в глаза.",

        (3, "1") => "Собака не реагирует на ваши слова.",
        (3, "2") => "Вы замечаете, что она даже не моргает.",

        _ => {
            player.add_event("Выберите 1 или 2.", "93");
            return true;
        }
    };

    player.add_event(response, "0");

    // После каждой встречи собака меняет местоположение
    match stage {
        1 => {
            player.level.monsters[index].x = 11;
            player.level.monsters[index].y = 11;

            player.add_event("Собака скрылась из виду.", "93");
        }

        2 => {
            player.level.monsters[index].x = 15;
            player.level.monsters[index].y = 2;

            player.add_event("Собака уходит вглубь подземелья.", "93");
        }

        3 => {
            player.level.monsters[index].kind = monster::MonsterKind::Impostor;

            player.level.monsters[index].name = "Подражатель";
            player.level.monsters[index].chasing = true;

            player.add_event("Силуэт собаки начинает меняться.", "91");

            player.add_event("Перед вами Подражатель. Приготовьтесь к бою!", "91");
        }

        _ => {}
    }

    true
}
