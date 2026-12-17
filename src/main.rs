mod exit;
mod wall;
mod levels; // ДОБАВЛЕНО: 01.12.26 уровни подземелья
mod block;
mod player;
mod frame;
mod render;
mod item; // ДОБАВЛЕНО: 08.12.26 предметы подземелья
mod chest; // ДОБАВЛЕНО: 08.12.26 шаблоны сундуков
mod puzzle; // ДОБАВЛЕНО: 09.12.26 головоломки подземелья
mod item_view; // ДОБАВЛЕНО: 10.12.26 рисунки предметов
mod hud; // ДОБАВЛЕНО: 10.12.26 игровой интерфейс
mod inventory; // ДОБАВЛЕНО: 13.12.26 взаимодействие с предметами
mod monster; // ДОБАВЛЕНО: 14.12.26 монстры подземелья
mod bonya; // ДОБАВЛЕНО: 17.12.26 спутник игрока
use std::io;
use block::Block;
use player::{Player, Step};
use render::{show, print_map};

// ДОБАВЛЕНО: 16.12.26 разговор с призрачным стражем
fn talk_to_ghost(player: &mut Player) -> bool {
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
    // ДОБАВЛЕНО: 16.12.26 разделение вариантов ответа
    println!("╠{}╦{}╣", "═".repeat(35), "═".repeat(36));
    println!(
        "║ {:<33} ║ {:<34} ║",
        "1. Обернусь, чтобы узнать,",
        "2. Продолжу идти,"
    );
    println!(
        "║ {:<33} ║ {:<34} ║",
        "   кто идёт за мной.",
        "   не оборачиваясь."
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
            player.add_event(
                &format!("Страж атакует! Вы потеряли {} HP.", damage),
                "91",
            );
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

// ДОБАВЛЕНО: 17.12.26 три встречи с Подражателем
fn talk_to_impostor(player: &mut Player) -> bool {
    let (x, y) = player.cell_at(1, 0);

    let index = match player.level.monster_index(x, y) {
        Some(index) => index,
        None => return false,
    };

    if player.level.monsters[index].kind
        != monster::MonsterKind::DisguisedImpostor
    {
        return false;
    }

    // Определяем встречу по координатам собаки
    let stage = match (x, y) {
        (3, 25) => 1,
        (11, 11) => 2,
        (15, 2) => 3,
        _ => return false,
    };

    let has_bone = player.inventory().iter().any(
        |item| matches!(item, item::Item::Bone)
    );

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

    println!(
        "║ {:<33} ║ {:<34} ║",
        first_answer,
        second_answer
    );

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

            player.add_event(
                "Собака скрылась из виду.",
                "93",
            );
        }

        2 => {
            player.level.monsters[index].x = 15;
            player.level.monsters[index].y = 2;

            player.add_event(
                "Собака уходит вглубь подземелья.",
                "93",
            );
        }

        3 => {
            player.level.monsters[index].kind =
                monster::MonsterKind::Impostor;

            player.level.monsters[index].name = "Подражатель";
            player.level.monsters[index].chasing = true;

            player.add_event(
                "Силуэт собаки начинает меняться.",
                "91",
            );

            player.add_event(
                "Перед вами Подражатель. Приготовьтесь к бою!",
                "91",
            );
        }

        _ => {}
    }

    true
}

// ДОБАВЛЕНО: 17.12.26 финальный экран победы
fn print_victory(player: &Player) {
    let border = "═".repeat(70);
    let gold = "38;2;223;183;76";

    println!("\n╔{}╗", border);
    println!("║\x1B[{}m{:^70}\x1B[0m║", gold, "П О Б Е Д А");
    println!("╠{}╣", border);

    // Золотая дверь
    for line in [
        "",
        "╔═══════════════╗",
        "║ ┌─────┬─────┐ ║",
        "║ │  ◆  │  ◆  │ ║",
        "║ │     │     │ ║",
        "║ ├─────┼─────┤ ║",
        "║ │    ●│●    │ ║",
        "║ │     │     │ ║",
        "║ │  ◇  │  ◇  │ ║",
        "║ └─────┴─────┘ ║",
        "╚═══════════════╝",
        "",
    ] {
        println!("║\x1B[{}m{:^70}\x1B[0m║", gold, line);
    }

    println!("║{:^70}║", "Золотая дверь открыта.");
    println!("║{:^70}║", "Подземелье осталось позади.");
    println!("║{:^70}║", "");

    println!("╠{}╣", border);

    println!("║ {:<68} ║", "Уровни пройдены: 5/5");

    if player.level.monsters.iter().any(|monster|
        monster.kind == monster::MonsterKind::Impostor
        && monster.health == 0
    ) {
        println!("║ \x1B[92m{:<68}\x1B[0m ║", "Подражатель: повержен");
    }

    let health = format!(
        "Здоровье: {}/{}",
        player.health(),
        player::MAX_HEALTH,
    );

    println!("║ {:<68} ║", health);

    // ДОБАВЛЕНО: 17.12.26 Боня в финале игры
    if player.bonya.joined {
        println!(
            "║ \x1B[92m{:<68}\x1B[0m ║",
            "Боня выбралась из подземелья вместе с вами."
        );
    }

    println!("╠{}╣", border);
    println!("║\x1B[{}m{:^70}\x1B[0m║", gold, "ВЫ ВЫЖИЛИ!");
    println!("╚{}╝", border);
}

// ДОБАВЛЕНО: 17.12.26 финальный экран поражения
fn print_defeat(player: &Player) {
    let border = "═".repeat(70);

    println!("\n╔{}╗", border);
    println!("║\x1B[91m{:^70}\x1B[0m║", "П О Р А Ж Е Н И Е");
    println!("╠{}╣", border);

    // Рисунок разбитого сердца
    for line in [
        "",
        "..RRR....RRR..",
        ".RRRRR..RRRRR.",
        "RRRRRR.RRRRRRR",
        "RRRRR.RRRRRRRR",
        "RRRRRR.RRRRRRR",
        ".RRRRRR.RRRRR.",
        "..RRRR.RRRRR..",
        "...RRRR.RRR...",
        "....RR.RRR....",
        ".....R.RR.....",
        "......R.......",
        "",
    ] {
        let picture = line.replace("R", "█").replace(".", " ");

        println!("║\x1B[91m{:^70}\x1B[0m║", picture);
    }

    println!("║\x1B[91m{:^70}\x1B[0m║", "ВЫ ПОГИБЛИ!");
    println!("║{:^70}║", "Подземелье не отпустило вас...");
    println!("║{:^70}║", "");

    println!("╠{}╣", border);

    let level = format!(
        "Текущий уровень: {} — {}",
        player.level.number,
        player.level.name
    );

    let completed = format!(
        "Уровни пройдены: {}/5",
        player.level.number.saturating_sub(1)
    );

    let health = format!(
        "Здоровье: {}/{}",
        player.health(),
        player::MAX_HEALTH
    );

    println!("║ {:<68} ║", level);
    println!("║ {:<68} ║", completed);
    println!("║ \x1B[91m{:<68}\x1B[0m ║", health);

    println!("╚{}╝", border);
}

fn main() {
    println!("ПОДЗЕМЕЛЬЕ");

    // пункт 3 игрок
    let first_level = levels::get_level(1).expect("Первый уровень не найден");
    let mut player = Player::new(first_level);
    
    println!("Найдите зелёную дверь выхода (X) и ключ от неё!");
    println!("Карта открывается постепенно, по мере того как вы идёте по подземелью.");

    // первый вывод показываем сразу, до первой команды
    show(&player);

    // пункт 1 ввод и вывод
    loop {
        // ДОБАВЛЕНО: 14.12.26 проверка смерти игрока
        // ИСПРАВЛЕНО: 17.12.26 отдельный экран поражения
        if player.health() == 0 {
            print_defeat(&player);
            
            println!("\nНажмите Enter для завершения игры...");

            let mut input = String::new();
            io::stdin().read_line(&mut input).expect("Ошибка ввода");
            break;
        }

    println!("\nВаш ход:");

        let mut command = String::new();
        // ИСПРАВЛЕНО: 28.10.26 - если ввод закончился (0 байт), выходим, а не крутимся вечно.
        let bytes = io::stdin()
            .read_line(&mut command)
            .expect("Ошибка ввода");
        if bytes == 0 {
            break;
        }

        // пункт 2 клавиши
        let command = command.trim();

        // ЗАМЕЧАНИЕ 4: "В match убрать повторение 'стена, дальше нельзя'" ИСПРАВЛЕНО: 14.10.26
        // ИСПРАВЛЕНО: 07.12.26 убрала лишнюю переменную action
        let result = match command {
            // ИСПРАВЛЕНО: 28.10.26 движение относительно взгляда игрока
            // ОТ ПРЕПОДА: Стоит лучше сделать соответствующие функции у игрока (идти вперед, идти влево и т.д)
            // Чтобы не писать здесь магические числа 1 и 0, а просто player.move_forward
            // и тогда как раз функции могут возвращать результат не просто Step::Moved, а, к примеру, Step::MovedForward
            // соответственно action не нужен
            // ИСПРАВЛЕНО: 07.12.26 добавлены отдельные методы движения
            "W" | "w" | "Ц" | "ц" => Some(player.move_forward()),
            "S" | "s"| "Ы" | "ы" => Some(player.move_backward()),
            
            // ОТ ПРЕПОДА: вместо R и L использовать A и D для поворотов
            // ИСПРАВЛЕНО: 13.12.26 убрала движение боком
            "A" | "a" | "Ф" | "ф" => {
                player.turn_left();
                player.add_event("Вы повернули налево!", "0");
                None
            }
            
            "D" | "d" | "В" | "в" => {
                player.turn_right();
                player.add_event("Вы повернули направо!", "0");
                None
            }
            
             // ИСПРАВЛЕНО: 18.11.26 лимит на карту убран, теперь видна только исследованная часть
             // ИСПРАВЛЕНО: 17.12.26 просмотр карты до нажатия Enter
             "M" | "m" | "Ь" | "ь" => {
                print_map(&player);
                println!("\n\x1B[95mНажмите Enter, чтобы продолжить...\x1B[0m");
                
                let mut input = String::new();
                if io::stdin().read_line(&mut input).expect("Ошибка ввода") == 0 {
                    break;
                }
                None
            }

            // ДОБАВЛЕНО: 08.12.26 просмотр инвентаря по клавише I
            // УБРАНО% 14.12.26 инвентарь видео справа от кадра, а полный список предметов доступен через U

            // ДОБАВЛЕНО: 14.12.26 атака монстра
            "F" | "f" | "А" | "а" => {
                player.attack();
                None
            }            

            // ДОБАВЛЕНО: 14.12.26 достать или убрать оружие
            "H" | "h" | "Р" | "р" => {
                match player.toggle_weapon() {
                    Some(true) => player.add_event(
                        "Вы достали оружие!", "92"
                    ),
                    Some(false) => player.add_event(
                        "Вы убрали оружие.", "0"
                    ),
                    None => player.add_event(
                        "Сначала выберите оружие в инвентаре.", "93"
                    ),
                }
                None
            }
            // ДОБАВЛЕНО: 13.12.26 взаимодействие с предметами инвентаря
            "U" | "u" | "Г" | "г" => {
                inventory::use_item(&mut player);
                None
            }

            // ДОБАВЛЕНО: 15.12.26 выбрасывание предмета
            "G" | "g" | "П" | "п" => {
                inventory::drop_item(&mut player);
                None
            }

            // ДОБАВЛЕНО: 08.12.26 подбор предмета по клавише E
            "E" | "e" | "У" | "у" => {
                match player.pick_item() {
                    Some(item) => player.add_event(
                        &format!("Вы подобрали: {}!", item),
                        "93",
                    ),
                    None => player.add_event("Здесь нет предметов.", "0"),
                }
                None
            }

            // ДОБАВЛЕНО: 09.12.26 чтение надписей на стенах
            // ИСПРАВЛЕНО: 16.12.26 чтение надписей и разговор с призраком
            // ИСПРАВЛЕНО: 17.12.26 взаимодействие с Боней
            "P" | "p" | "З" | "з" => {
                if !bonya::interact(&mut player)
                && !talk_to_impostor(&mut player)
                && !talk_to_ghost(&mut player)
                {
                    let (x, y) = player.cell_at(1, 0);
                    if player.block_ahead() == Block::Wall {
                        puzzle::read_wall_hint(player.level.number, x, y);
                    } else {
                        player.add_event("Перед вами нет надписи.", "0");
                    }
                }
                None
            }

            
            // ДОБАВЛЕНО: 18.11.26 двери открываются и закрываются по команде
            // ИСПРАВЛЕНО: 08.12.26 для запертой двери нужен ключ
            "O" | "o" | "Щ" | "щ" => {
                match player.block_ahead() {
                    Block::Door => {
                        player.set_door_ahead(true);
                        println!("Вы открыли дверь!");
                    }
                    Block::LockedDoor => {
                        if player.unlock_door_ahead() {
                            println!("Вы отперли дверь ржавым ключом!");
                        } else {
                            println!("Дверь заперта. Вам нужен ключ.");
                        }
                    }
                    Block::OpenDoor => println!("Дверь уже открыта."),

                    // ДОБАВЛЕНО: 09.12.26 выбор одной из четырёх дверей
                    Block::PuzzleDoor(number) => {
                        if !player.has_exit_key() {
                            player.add_event("Найдите ключ этого этажа.", "93");
                        } else if player.unlock_exit_ahead() {
                            player.add_event("Вы выбрали правильную дверь!", "92");
                            player.add_event("Вы открыли дверь выхода!", "92");
                        } else {
                            // ДОБАВЛЕНО: 17.12.26 урон за неправильный выбор двери
                            player.take_damage(1);
                            player.add_event(
                                "Неправильная дверь! Вы потеряли 1 HP.",
                                "91",
                            );
                            match number {
                                2 => player.add_event(
                                    "За дверью послышалось низкое рычание...", "91"
                                ),
                                3 => player.add_event(
                                    "Кто-то резко ударил в дверь изнутри!", "91"
                                ),
                                4 => player.add_event(
                                    "Из замочной скважины потянуло холодом...", "96"
                                ),
                                _ => {}
                            }
                            player.add_event(
                                "Дверь осталась запертой. Ключ сохранён.", "93"
                            );
                        }
                    }

                    // ДОБАВЛЕНО: 09.12.26 открытие выхода специальным ключом
                    // ИСПРАВЛЕНО: 09.12.26 теперь нужно решить головоломку
                    // ИСПРАВЛЕНО: 17.12.26 сообщения о выходе в журнале событий
                    Block::LockedExit => {
                        if !player.has_exit_key() {
                            player.add_event(
                                "Выход заперт. Найдите ключ этого этажа.",
                                "93",
                            );
                        } else if puzzle::solve(player.level.number) {
                            if player.unlock_exit_ahead() {
                                player.add_event("Вы открыли дверь выхода!", "92");
                            }
                        } else {
                            player.add_event("Неверный ответ!", "91");
                            player.add_event("Из-за двери послышался странный шорох...", "91");
                            player.add_event("Дверь осталась запертой. Ключ сохранён.", "93");
                        }
                    }
                    Block::Exit => println!("Выход уже открыт."),
                    
                    // ДОБАВЛЕНО: 08.12.26 открытие сундуков
                    Block::Chest(_) => {
                        if let Some(item) = player.open_chest_ahead() {
                            player.add_event(
                                &format!("Вы открыли сундук! Внутри: {}.", item),
                                "93",
                            );
                        }
                    }
                    Block::OpenChest => player.add_event(
                        "Сундук уже открыт и пуст.",
                        "93",
                    ),
                    _ => player.add_event(
                        "Перед вами нет двери или сундука.",
                        "0",
                    ),
                }
                None
            }
            "C" | "c" | "С" | "с" => {
                match player.block_ahead() {
                    Block::OpenDoor => {
                        let (x, y) = player.cell_at(1, 0);
                        // ДОБАВЛЕНО: 15.12.26 монстр мешает закрыть дверь
                        if player.level.monster_index(x, y).is_some() {
                            player.add_event(
                                "Существо мешает закрыть дверь!",
                                "91",
                            );
                        } else {
                            player.set_door_ahead(false);
                            println!("Вы закрыли дверь!");
                        }
                    }
                    Block::Door => println!("Дверь уже закрыта."),
                    Block::LockedDoor => println!("Дверь уже заперта."),
                    _ => println!("Перед вами нет двери."),
                    
                }
                None
            }
            
            // УБРАНО: 28.10.26 команды V и E и F больше не нужны, так как стены и выход рисуются автоматически после каждого хода.
            // ОТ ПРЕПОДА: убрать выход по Q, так как игрок может случайно нажать эту клавишу
            // ИСПРАВЛЕНО: 13.12.26 команда Q удалена
            
            _ => {
                println!("Неизвестная команда. Попробуйте ещё раз.");
                None
            }
        };
       
        // ИСПРАВЛЕНО: 14.10.26 единый вывод сообщения о движении, убирает дублирование кода
        // ИСПРАВЛЕНО: 07.12.26 результат движения содержит направление
        if let Some(result) = result {
            // ИСПРАВЛЕНО: 18.11.26 у закрытой двери своё сообщение
            match result {
                Step::MovedForward => player.add_event("Вы идёте вперёд!", "0"),
                Step::MovedBackward => player.add_event("Вы идёте назад!", "0"),
                Step::Wall => player.add_event("Стена! Дальше нельзя.", "91"),
                Step::ClosedDoor => player.add_event("Дверь закрыта! Нажмите O/Щ.", "93"),
                Step::LockedDoor => player.add_event("Дверь заперта! Вам нужен ключ.", "93"),
                Step::Chest => player.add_event("Перед вами сундук! Дальше нельзя.", "93"),
                Step::LockedExit => player.add_event("Выход заперт! Найдите специальный ключ.", "93"),
                Step::Monster => player.add_event("Существо преградило вам путь!", "91"),
            }
        }

        // ДОБАВЛЕНО: 15.12.26 монстры действуют после движения игрока
        // ИСПРАВЛЕНО: 15.12.26 неудачный шаг тоже считается ходом
        if result.is_some()
        && player.level.get_block(player.x as isize, player.y as isize) != Block::Exit
        {
            player.update_monsters();
        }

        // ДОБАВЛЕНО: 11.11.26, Ура, победа, если игрок дошёл до выхода
        // ИСПРАВЛЕНО: 01.12.26 на уровнях 1-4 выход ведёт на следующий этаж,
        // а на пятом уровне игрок побеждает.
        if player.level.get_block(player.x as isize, player.y as isize) == Block::Exit {
            if let Some(next_level) = levels::get_level(player.level.number + 1) {
                levels::print_transition(&player.level, &next_level);

                // Ждём Enter перед загрузкой следующей карты
                let mut input = String::new();
                if io::stdin().read_line(&mut input).expect("Ошибка ввода") == 0 {
                    break;
                }
                player.load_level(next_level);

            } else {
                // ИСПРАВЛЕНО: 17.12.26 финальный экран победы
                print_victory(&player);

                println!("\nНажмите Enter для завершения игры...");

                let mut input = String::new();
                io::stdin().read_line(&mut input).expect("Ошибка ввода");

                break;
            }
        }

        // координаты и вид со стенами (после перехода уже на новом уровне)
        show(&player);
    }
}