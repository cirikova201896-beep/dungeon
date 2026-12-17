mod block;
mod bonya; // спутник игрока
mod chest; // шаблоны сундуков
mod dialogue;
mod exit;
mod frame;
mod hud; // игровой интерфейс
mod inventory; // взаимодействие с предметами
mod item; // предметы подземелья
mod item_view; // рисунки предметов
mod levels; // уровни подземелья
mod monster; // монстры подземелья
mod monster_view; // Отрисовка монстров
mod player;
mod puzzle; // головоломки подземелья
mod render;
mod wall; // Диалоги с существами
use block::Block;
use player::{Player, Step};
use render::{print_map, show};
use std::io;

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
        // проверка смерти игрока
        // отдельный экран поражения
        if player.health() == 0 {
            hud::print_defeat(&player);

            println!("\nНажмите Enter для завершения игры...");

            let mut input = String::new();
            io::stdin().read_line(&mut input).expect("Ошибка ввода");
            break;
        }

        println!("\nВаш ход:");

        let mut command = String::new();
        // если ввод закончился (0 байт), выходим, а не крутимся вечно.
        let bytes = io::stdin().read_line(&mut command).expect("Ошибка ввода");
        if bytes == 0 {
            break;
        }

        // пункт 2 клавиши
        let command = command.trim();

        // ЗАМЕЧАНИЕ 4: "В match убрать повторение 'стена, дальше нельзя'" ИСПРАВЛЕНО: 14.10.26
        // убрала лишнюю переменную action
        let result = match command {
            // движение относительно взгляда игрока
            // ОТ ПРЕПОДА: Стоит лучше сделать соответствующие функции у игрока (идти вперед, идти влево и т.д)
            // Чтобы не писать здесь магические числа 1 и 0, а просто player.move_forward
            // и тогда как раз функции могут возвращать результат не просто Step::Moved, а, к примеру, Step::MovedForward
            // соответственно action не нужен
            // добавлены отдельные методы движения
            "W" | "w" | "Ц" | "ц" => Some(player.move_forward()),
            "S" | "s" | "Ы" | "ы" => Some(player.move_backward()),

            // ОТ ПРЕПОДА: вместо R и L использовать A и D для поворотов
            // убрала движение боком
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

            // лимит на карту убран, теперь видна только исследованная часть
            // просмотр карты до нажатия Enter
            "M" | "m" | "Ь" | "ь" => {
                print_map(&player);
                println!("\n\x1B[95mНажмите Enter, чтобы продолжить...\x1B[0m");

                let mut input = String::new();
                if io::stdin().read_line(&mut input).expect("Ошибка ввода") == 0 {
                    break;
                }
                None
            }

            // просмотр инвентаря по клавише I
            // УБРАНО% 14.12.26 инвентарь видео справа от кадра, а полный список предметов доступен через U

            // атака монстра
            "F" | "f" | "А" | "а" => {
                player.attack();
                None
            }

            // достать или убрать оружие
            "H" | "h" | "Р" | "р" => {
                match player.toggle_weapon() {
                    Some(true) => player.add_event("Вы достали оружие!", "92"),
                    Some(false) => player.add_event("Вы убрали оружие.", "0"),
                    None => player.add_event("Сначала выберите оружие в инвентаре.", "93"),
                }
                None
            }
            // взаимодействие с предметами инвентаря
            "U" | "u" | "Г" | "г" => {
                inventory::use_item(&mut player);
                None
            }

            // выбрасывание предмета
            "G" | "g" | "П" | "п" => {
                inventory::drop_item(&mut player);
                None
            }

            // подбор предмета по клавише E
            "E" | "e" | "У" | "у" => {
                match player.pick_item() {
                    Some(item) => player.add_event(&format!("Вы подобрали: {}!", item), "93"),
                    None => player.add_event("Здесь нет предметов.", "0"),
                }
                None
            }

            // чтение надписей на стенах
            // чтение надписей и разговор с призраком
            // взаимодействие с Боней
            "P" | "p" | "З" | "з" => {
                if !bonya::interact(&mut player)
                    && !dialogue::talk_to_impostor(&mut player)
                    && !dialogue::talk_to_ghost(&mut player)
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

            // двери открываются и закрываются по команде
            // для запертой двери нужен ключ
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

                    // выбор одной из четырёх дверей
                    Block::PuzzleDoor(number) => {
                        if !player.has_exit_key() {
                            player.add_event("Найдите ключ этого этажа.", "93");
                        } else if player.unlock_exit_ahead() {
                            player.add_event("Вы выбрали правильную дверь!", "92");
                            player.add_event("Вы открыли дверь выхода!", "92");
                        } else {
                            // урон за неправильный выбор двери
                            player.take_damage(1);
                            player.add_event("Неправильная дверь! Вы потеряли 1 HP.", "91");
                            match number {
                                2 => player
                                    .add_event("За дверью послышалось низкое рычание...", "91"),
                                3 => player.add_event("Кто-то резко ударил в дверь изнутри!", "91"),
                                4 => player
                                    .add_event("Из замочной скважины потянуло холодом...", "96"),
                                _ => {}
                            }
                            player.add_event("Дверь осталась запертой. Ключ сохранён.", "93");
                        }
                    }

                    // открытие выхода специальным ключом
                    // теперь нужно решить головоломку
                    // сообщения о выходе в журнале событий
                    Block::LockedExit => {
                        // На последнем уровне сначала нужно победить босса
                        if player.level.number == 5
                            && player
                                .level
                                .monsters
                                .iter()
                                .any(|monster| monster.health > 0)
                        {
                            player.add_event("Сначала победите Подражателя!", "91");
                        } else if !player.has_exit_key() {
                            player.add_event("Выход заперт. Найдите ключ этого этажа.", "93");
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

                    // открытие сундуков
                    Block::Chest(_) => {
                        if let Some(item) = player.open_chest_ahead() {
                            player
                                .add_event(&format!("Вы открыли сундук! Внутри: {}.", item), "93");
                        }
                    }
                    Block::OpenChest => player.add_event("Сундук уже открыт и пуст.", "93"),
                    _ => player.add_event("Перед вами нет двери или сундука.", "0"),
                }
                None
            }
            "C" | "c" | "С" | "с" => {
                match player.block_ahead() {
                    Block::OpenDoor => {
                        let (x, y) = player.cell_at(1, 0);
                        // монстр мешает закрыть дверь
                        if player.level.monster_index(x, y).is_some() {
                            player.add_event("Существо мешает закрыть дверь!", "91");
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

            _ => {
                println!("Неизвестная команда. Попробуйте ещё раз.");
                None
            }
        };

        // единый вывод сообщения о движении, убирает дублирование кода
        // результат движения содержит направление
        if let Some(result) = result {
            // у закрытой двери своё сообщение
            match result {
                Step::MovedForward => player.add_event("Вы идёте вперёд!", "0"),
                Step::MovedBackward => player.add_event("Вы идёте назад!", "0"),
                Step::Wall => player.add_event("Стена! Дальше нельзя.", "91"),
                Step::ClosedDoor => player.add_event("Дверь закрыта! Нажмите O/Щ.", "93"),
                Step::LockedDoor => player.add_event("Дверь заперта! Вам нужен ключ.", "93"),
                Step::Chest => player.add_event("Перед вами сундук! Дальше нельзя.", "93"),
                Step::LockedExit => {
                    player.add_event("Выход заперт! Найдите специальный ключ.", "93")
                }
                Step::Monster => player.add_event("Существо преградило вам путь!", "91"),
            }
        }

        // монстры действуют после движения игрока
        // неудачный шаг тоже считается ходом
        if result.is_some()
            && player.level.get_block(player.x as isize, player.y as isize) != Block::Exit
        {
            player.update_monsters();
        }

        // Ура, победа, если игрок дошёл до выхода
        // на уровнях 1-4 выход ведёт на следующий этаж,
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
                // финальный экран победы
                hud::print_victory(&player);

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
