use std::fmt;

// предметы, которые можно найти в подземелье
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Item {
    Key,            // Ключ для запертой двери
    ExitKey(usize), // ключ выхода с номером уровня
    Medkit,         // Аптечка для восстановления здоровья
    WoodenSword,    // оружие игрока
    IronSword,
    CursedSword,
    Bone,        // Косточка для собаки
    Note(usize), // записка с номером этажа
}

// названия предметов для вывода в инвентаре
impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Item::Key => "Ржавый ключ",
            Item::ExitKey(number) => return write!(f, "Ключ выхода (этаж {})", number),
            Item::Medkit => "Аптечка",
            Item::WoodenSword => "Деревянный меч",
            Item::IronSword => "Железный меч",
            Item::CursedSword => "Проклятый меч",
            Item::Bone => "Косточка",
            Item::Note(number) => return write!(f, "Записка № {}", number),
        };
        write!(f, "{}", name)
    }
}

// урон разных видов оружия
impl Item {
    pub fn damage(&self) -> usize {
        match self {
            Item::WoodenSword => 1,
            Item::IronSword => 2,
            Item::CursedSword => 3,
            _ => 0,
        }
    }
}
