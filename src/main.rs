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
use std::io;
use block::Block;
use player::{Player, Step};
use render::{show, print_map};

fn main() {
    println!("ПОДЗЕМЕЛЬЕ");

    // пункт 3 игрок
    // ИСПРАВЛЕНО: 01.12.26 начинаем с первого уровня, а не с карты 25х29
   let first_level = levels::get_level(1).expect("Первый уровень не найден");
   let mut player = Player::new(first_level);

    println!("Найдите зелёную дверь выхода (X) и ключ от неё!");
       println!("Карта открывается постепенно, по мере того как вы идёте по подземелью.");

    // первый вывод показываем сразу, до первой команды
    show(&player);

    // пункт 1 ввод и вывод
    loop {
        // ДОБАВЛЕНО: 14.12.26 проверка смерти игрока
        if player.health() == 0 {
            println!("\n\x1B[91mВЫ ПОГИБЛИ!\x1B[0m");
            println!("Подземелье не отпустило вас...");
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
             "M" | "m" | "Ь" | "ь" => {
                print_map(&player);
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
            "P" | "p" | "З" | "з" => {
                let (x, y) = player.cell_at(1, 0);
                
                if player.block_ahead() == Block::Wall {
                    puzzle::read_wall_hint(player.level.number, x, y);
                } else {
                    println!("Перед вами нет надписи.");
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
                            println!("Найдите ключ этого этажа.");
                        } else if player.unlock_exit_ahead() {
                            println!("Вы выбрали правильную дверь!");
                            println!("Вы открыли дверь выхода!");
                        } else {

                            println!("Вы выбрали неправильную дверь.");
                            
                            match number {
                                2 => println!("За дверью послышалось низкое рычание..."),
                                3 => println!("Кто-то резко ударил в дверь изнутри!"),
                                4 => println!("Из замочной скважины потянуло холодом..."),
                                _ => {}
                            }
                            
                            println!("Дверь осталась запертой. Ключ сохранён.");
                        }
                    }

                    // ДОБАВЛЕНО: 09.12.26 открытие выхода специальным ключом
                    // ИСПРАВЛЕНО: 09.12.26 теперь нужно решить головоломку
                    Block::LockedExit => {
                        if !player.has_exit_key() {
                            println!("Выход заперт. Найдите ключ этого этажа.");
                        } else if puzzle::solve(player.level.number) {
                            if player.unlock_exit_ahead() {
                                println!("Вы открыли дверь выхода!");
                            }
                        } else {
                            println!("Неверный ответ. Дверь остаётся запертой.");
                            println!("Из-за двери послышался странный шорох...");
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
                println!("\nВы нашли выход! Все пять уровней пройдены. Победа!");
                break;
            }
        }

        // координаты и вид со стенами (после перехода уже на новом уровне)
        show(&player);
    }
}