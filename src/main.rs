mod exit;
mod wall;
mod levels; // ДОБАВЛЕНО: 01.12.26 уровни подземелья
mod block;
mod player;
mod frame;
mod render;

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

    println!("Найдите выход (X)! Его дверь зелёная.");
    println!("Команды: W - вперёд, S - назад, A - влево, D - вправо | R - повернуть направо, L - налево | O - открыть дверь, C - закрыть дверь | M - карта | Q - выход");
    println!("Карта открывается постепенно, по мере того как вы идёте по подземелью.");

    // первый вывод показываем сразу, до первой команды
    show(&player);

    // пункт 1 ввод и вывод
    loop {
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
        let mut result = Step::Moved;
        let mut action = "";

        match command {
            // ИСПРАВЛЕНО: 28.10.26 движение относительно взгляда игрока
            // ОТ ПРЕПОДА: Стоит лучше сделать соответствующие функции у игрока (идти вперед, идти влево и т.д)
            // Чтобы не писать здесь магические числа 1 и 0, а просто player.move_forward
            // и тогда как раз функции могут возвращать результат не просто Step::Moved, а, к примеру, Step::MovedForward
            // соответственно action не нужен
            "W" | "w" => { result = player.step(1, 0); action = "вперёд"; }
            "S" | "s" => { result = player.step(-1, 0); action = "назад"; }
            "A" | "a" => { result = player.step(0, -1); action = "влево"; }
            "D" | "d" => { result = player.step(0, 1); action = "вправо"; }

            "R" | "r" => {
                player.turn_right();
                println!("Вы повернули направо!");
            }
            "L" | "l" => {
                player.turn_left();
                println!("Вы повернули налево!");
            }

            // ИСПРАВЛЕНО: 18.11.26 лимит на карту убран, теперь видна только исследованная часть
            "M" | "m" => print_map(&player),

            // ДОБАВЛЕНО: 18.11.26 двери открываются и закрываются по команде (дверь должна быть прямо перед игроком)
            "O" | "o" => match player.block_ahead() {
                Block::Door => {
                    player.set_door_ahead(true);
                    println!("Вы открыли дверь!");
                }
                Block::OpenDoor => println!("Дверь уже открыта."),
                _ => println!("Перед вами нет двери."),
            },
            "C" | "c" => match player.block_ahead() {
                Block::OpenDoor => {
                    player.set_door_ahead(false);
                    println!("Вы закрыли дверь!");
                }
                Block::Door => println!("Дверь уже закрыта."),
                _ => println!("Перед вами нет двери."),
            },

            // УБРАНО: 28.10.26 команды V и E и F больше не нужны, так как стены и выход рисуются автоматически после каждого хода.
            "Q" | "q" => {
                println!("Вы вышли из подземелья.");
                break;
            }

            _ => println!("Неизвестная команда. Попробуйте ещё раз."),
        }

        // ИСПРАВЛЕНО: 14.10.26 единый вывод сообщения о движении, убирает дублирование кода
        if !action.is_empty() {
            // ИСПРАВЛЕНО: 18.11.26 у закрытой двери своё сообщение
            match result {
                Step::Moved => println!("Вы идёте {}!", action),
                Step::Wall => println!("Стена! Дальше нельзя"),
                Step::ClosedDoor => println!("Дверь закрыта! Откройте её командой O."),
            }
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