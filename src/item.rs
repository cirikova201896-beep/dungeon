use std::fmt;

// ДОБАВЛЕНО: 08.12.26 предметы, которые можно найти в подземелье
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Item {
    Key,     // Ключ для запертой двери
    ExitKey(usize),// ДОБАВЛЕНО: 09.12.26 ключ выхода с номером уровня
    Bandage, // Бинт для восстановления здоровья
    Bone,    // Косточка для собаки
    Note,    // Записка с подсказкой
}

// ДОБАВЛЕНО: 08.12.26 названия предметов для вывода в инвентаре
impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Item::Key => "Ржавый ключ",
            Item::ExitKey(number) => return write!(f, "Ключ выхода (этаж {})", number),
            Item::Bandage => "Бинт",
            Item::Bone => "Косточка",
            Item::Note => "Записка",
        };
        write!(f, "{}", name)
    }
}