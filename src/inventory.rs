use crate::item::Item;
use crate::player::Player;
use crate::render::print_inventory;
use std::io;

// использование предметов из инвентаря
pub fn use_item(player: &mut Player) {
    if player.inventory().is_empty() {
        println!("Инвентарь пуст.");
        return;
    }

    // полный инвентарь выводится только при наличии более 7 предметов
    if player.inventory().len() > 7 {
        print_inventory(player);
    }

    println!("Введите номер предмета, который хотите использовать:");

    let mut input = String::new();

    if io::stdin().read_line(&mut input).expect("Ошибка ввода") == 0 {
        return;
    }

    // Переводим введённую строку в число
    let number = match input.trim().parse::<usize>() {
        Ok(number) if number > 0 => number,
        _ => {
            println!("Неверный номер предмета.");
            return;
        }
    };

    // Нумерация предметов начинается с 1, а индексы с 0
    match player.inventory().get(number - 1) {
        Some(Item::Note(number)) => read_note(*number),

        // использование аптечки
        Some(Item::Medkit) => {
            if player.use_medkit(number - 1) {
                player.add_event(
                    &format!("Вы использовали аптечку! Здоровье: {}/5", player.health()),
                    "92",
                );
            } else {
                player.add_event("У ВАС УЖЕ ПОЛНОЕ ЗДОРОВЬЕ!", "92");
            }
        }

        // выбор оружия из инвентаря
        Some(item)
            if matches!(
                item,
                Item::WoodenSword | Item::IronSword | Item::CursedSword
            ) =>
        {
            let weapon = *item;
            player.equip_weapon(weapon);
            player.add_event(&format!("Вы экипировали: {}!", weapon), "92");
        }

        Some(_) => println!("Этот предмет пока нельзя использовать таким способом."),
        None => println!("Предмета с таким номером нет."),
    }
}

// выбор предмета для выбрасывания
pub fn drop_item(player: &mut Player) {
    if player.inventory().is_empty() {
        player.add_event("Инвентарь пуст.", "0");
        return;
    }

    if player.inventory().len() > 7 {
        print_inventory(player);
    }

    println!("Введите номер предмета, который хотите выбросить:");

    let mut input = String::new();

    if io::stdin().read_line(&mut input).expect("Ошибка ввода") == 0 {
        return;
    }

    match input.trim().parse::<usize>() {
        Ok(number) if number > 0 => player.drop_item(number - 1),
        _ => player.add_event("Неверный номер предмета.", "93"),
    }
}

// содержание записок пяти уровней
fn read_note(number: usize) {
    let text = match number {
        1 => {
            "Сегодня я встретил собаку.\n\
              Она казалась маленькой и безобидной.\n\
              Но за всё это время она ни разу не моргнула.\n\
              Не доверяй всему, что выглядит дружелюбным."
        }

        2 => {
            "На стенах я обнаружил четыре послания.\n\
              Каждое скрывает одну цифру.\n\
              Важно соблюдать порядок фрагментов.\n\
              Надеюсь, это поможет мне выбраться."
        }

        3 => {
            "Здесь проводились эксперименты.\n\
              Я нашёл записи одного из исследователей.\n\
              Кажется, они пытались создать что-то живое.\n\
              Но однажды эксперимент вышел из-под контроля."
        }

        4 => {
            "Я слышу голоса за дверями.\n\
              Каждый из них обещает показать мне выход.\n\
              Но доверять им нельзя.\n\
              Они знают, чего я боюсь."
        }

        5 => {
            "Теперь я понимаю, что произошло.\n\
              Эти существа научились подражать собакам.\n\
              Они наблюдают за нами и изучают наше поведение.\n\
              Если найдёшь архив, прочитай его внимательно."
        }

        _ => "Текст записки невозможно разобрать.",
    };

    println!("\n\x1B[33m========== ЗАПИСКА № {} ==========", number);
    println!("\n{}", text);
    println!("\n==================================\x1B[0m");

    println!("Нажмите Enter, чтобы продолжить...");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Ошибка ввода");
}
