use crate::block::Block;
use crate::levels::Level; // ДОБАВЛЕНО: 01.12.26 структура уровня подземелья
use std::fmt;
use crate::item::Item;

// ДОБАВЛЕНО: 14.12.26 макс. здоровье игрока

pub const MAX_HEALTH: usize =5;

// ИЗМЕНЕНО: 07.12.26 вынесла игрока и его методы в отдельный файл

// ЗАМЕЧАНИЕ 3: "Через типаж в derive" ИСПРАВЛЕНО: 14.10.26
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    North,
    East,
    South,
    West,
}

// ДОБАВЛЕНО: 07.12.26 вывод направления через Display
impl fmt::Display for Direction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Direction::North => "Север",
            Direction::East => "Восток",
            Direction::South => "Юг",
            Direction::West => "Запад",
        };
        write!(f, "{}", name)
    }
}

// !!!!!!!!! ИСПРАВЛЕНО: 01.12.26 get_block перенесён в levels.rs!! теперь блок берём из текущей карты, а не только из MAZE.
// УБРАНО: 07.12.26 старый закомментированный get_block
// ДОБАВЛЕНО: 18.11.26 результат шага: прошли, упёрлись в стену или в закрытую дверь
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Step {
    MovedForward,
    MovedBackward,
    Wall,
    ClosedDoor,
    LockedDoor, // ДОБАВЛЕНО: 08.12.26 игрок упёрся в запертую дверь
    Chest, // ДОБАВЛЕНО: 08.12.26 игрок упёрся в сундук
    LockedExit, // ДОБАВЛЕНО: 09.12.26 игрок упёрся в запертый выход
    Monster, // ДОБАВЛЕНО: 14.12.26 столкновение с монстром
}

// пункт 3 игрок
// Координаты и направление находятся внутри структуры
pub struct Player {
    pub x: usize,
    pub y: usize,
    direction: Direction,
    // ДОБАВЛЕНО: 01.12.26 текущий уровень подземелья
    pub level: Level,
    // ДОБАВЛЕНО: 17.12.26 спутник игрока
    pub bonya: crate::bonya::Bonya,
    // ДОБАВЛЕНО: 18.11.26 какие клетки карты уже открыты (типо туман войны), индексы [y][x]
    // ИСПРАВЛЕНО: 01.12.26 размер зависит от текущей карты
    pub seen: Vec<Vec<bool>>,

    // ДОБАВЛЕНО: 08.12.26 инвентарь игрока, хранит найденные предметы
    inventory: Vec<Item>,
    // ДОБАВЛЕНО: 14.12.26 текущее состояние игрока
    health: usize,
    weapon: Option<Item>, // ДОБАВЛЕНО: 14.12.26 экипированное оружие
    weapon_drawn: bool, // ДОБАВЛЕНО: 14.12.26 оружие в руках
    // ДОБАВЛЕНО: 14.12.26 журнал последних событий
    events: Vec<(String, &'static str)>,
    // ДОБАВЛЕНО: 18.11.26 отдельный массив открытых дверей
    // ИСПРАВЛЕНО: 01.12.26 размер зависит от текущей карты
    // УБРАНО: 07.12.26 теперь состояние двери хранится в самой карте
}

// методы игрока (Создание игрока)
impl Player {
      // ИСПРАВЛЕНО: 28.10.26  игрок смотрит на восток, там длинный коридор
    // ИСПРАВЛЕНО: 01.12.26 стартовые координаты и направление берём из уровня
    pub fn new(level: Level) -> Self {
        let mut player = Self {
            x: level.start_x,
            y: level.start_y,
            direction: level.direction,
            seen: vec![vec![false; level.width]; level.height],
            // ДОБАВЛЕНО: 08.12.26 в начале игры инвентарь пустой
            inventory: Vec::new(),
            health: MAX_HEALTH,
            weapon: None,
            weapon_drawn: false,
            events: Vec::new(),
            bonya: crate::bonya::Bonya::new(),
            level,
        };
        // стартовая клетка и всё вокруг неё сразу открыты
        player.reveal();
        player
    }

    // ДОБАВЛЕНО: 01.12.26 загрузка следующего уровня.
    // Координаты, направление и туман войны меняются для новой карты
    // ИСПРАВЛЕНО: 07.12.26 состояние дверей хранится в самой карте
    pub fn load_level(&mut self, level: Level) {
        self.x = level.start_x;
        self.y = level.start_y;
        self.direction = level.direction;
        self.seen = vec![vec![false; level.width]; level.height];
        self.level = level;
        // ДОБАВЛЕНО: 17.12.26 Боня переходит на следующий этаж
        self.bonya.position = None;
        self.reveal();
    }

    // ДОБАВЛЕНО: 18.11.26 открывает клетку игрока и 8 клеток вокруг неё,
    // чтобы за нами на карте оставался след из пола и стен коридора
    fn reveal(&mut self) {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let nx = self.x as isize + dx;
                let ny = self.y as isize + dy;
                // ИСПРАВЛЕНО: 01.12.26 проверяем границы текущего уровня
                if nx >= 0 && ny >= 0 && nx < self.level.width as isize && ny < self.level.height as isize {
                    self.seen[ny as usize][nx as usize] = true;
                }
            }
        }
    }

    // Куда смотрит игрок и где у него правая рука: ((вперёд), (вправо)).
    fn vectors(&self) -> ((isize, isize), (isize, isize)) {
        match self.direction {
            Direction::North => ((0, 1), (1, 0)),
            Direction::East => ((1, 0), (0, -1)),
            Direction::South => ((0, -1), (-1, 0)),
            Direction::West => ((-1, 0), (0, 1)),
        }
    }

    // Координаты клетки относительно игрока:
    // forward это на сколько клеток вперёд, side это на сколько вправо (минус = влево).
    pub fn cell_at(&self, forward: isize, side: isize) -> (isize, isize) {
        let ((fx, fy), (rx, ry)) = self.vectors();
        (
            self.x as isize + fx * forward + rx * side,
            self.y as isize + fy * forward + ry * side,
        )
    }

    // ЗАМЕЧАНИЕ 2: "Всё движения и повороты сократить и упростить"
    // ИСПРАВЛЕНО: 28.10.26 один метод на все 4 клавиши, и движение теперь идёт относительно взгляда
    // ИСПРАВЛЕНО: 07.12.26 метод возвращает результат с направлением движения
    fn step(&mut self, forward: isize, side: isize, result: Step) -> Step {
        let (new_x, new_y) = self.cell_at(forward, side);
        
        // ДОБАВЛЕНО: 14.12.26 монстр не пропускает игрока
        if self.level.monster_index(new_x, new_y).is_some() {
            return Step::Monster;
        }
        // ИСПРАВЛЕНО: 18.11.26 закрытая дверь не пускает, как стена, но сообщение у неё своё
        match self.block_at(new_x, new_y) {
            Block::Wall => return Step::Wall,
            // ИСПРАВЛЕНО: 08.12.26 запертая дверь тоже не пропускает игрока
            Block::Door => return Step::ClosedDoor,
            Block::LockedDoor => return Step::LockedDoor,
            Block::LockedExit => return Step::LockedExit, // ДОБАВЛЕНО: 09.12.26 нельзя пройти через запертый выход
            Block::PuzzleDoor(_) => return Step::ClosedDoor, // ДОБАВЛЕНО: 09.12.26 закрытые двери головоломки не пропускают игрока
            Block::Chest(_) | Block::OpenChest => return Step::Chest,
            _ => {}
        }

        // ДОБАВЛЕНО: 17.12.26 Боня следует за игроком
        if self.bonya.joined {
            self.bonya.position = Some((
                self.x as isize,
                self.y as isize,
            ));
            self.bonya.sitting = false;
        }

        self.x = new_x as usize;
        self.y = new_y as usize;
        // ДОБАВЛЕНО: 18.11.26 после каждого шага открываем карту вокруг игрока
        self.reveal();
        result
    }
    // ИСПРАВЛЕНО: 07.12.26 отдельные методы движения по замечанию препода
    // Движение вперёд
    pub fn move_forward(&mut self) -> Step {
        self.step(1, 0, Step::MovedForward)
    }
    // Движение назад
    pub fn move_backward(&mut self) -> Step {
        self.step(-1, 0, Step::MovedBackward)
    }

    // УБРАНО: 13.12.26 методы движения влево и вправо и теперь A и D отвечают за повороты

    // ДОБАВЛЕНО: 18.11.26 блок с учётом открытых дверей
    // ИСПРАВЛЕНО: 07.12.26 состояние двери берём сразу из карты
    pub fn block_at(&self, x: isize, y: isize) -> Block {
        self.level.get_block(x, y)
    }

    // ДОБАВЛЕНО: 18.11.26 что находится прямо перед игроком
    pub fn block_ahead(&self) -> Block {
        let (x, y) = self.cell_at(1, 0);
        self.block_at(x, y)
    }

    // ДОБАВЛЕНО: 18.11.26 открыть (true) или закрыть (false) дверь прямо перед игроком
    // ИСПРАВЛЕНО: 07.12.26 меняем блок карты через IndexMut
    pub fn set_door_ahead(&mut self, open: bool) {
        let (x, y) = self.cell_at(1, 0);
        let block = self.level.get_block(x, y);
        
        if block == Block::Door || block == Block::OpenDoor {
            if open {
                self.level[(x as usize, y as usize)] = Block::OpenDoor;
            } else {
                self.level[(x as usize, y as usize)] = Block::Door;
            }
        }
    }
        // ДОБАВЛЕНО: 08.12.26 открытие запертой двери с помощью ключа
    pub fn unlock_door_ahead(&mut self) -> bool {
        let (x, y) = self.cell_at(1, 0);

        // Проверяем, действительно ли перед игроком запертая дверь
        if self.block_ahead() != Block::LockedDoor {
            return false;
        }

        // Ищем ключ в инвентаре
        if let Some(index) = self.inventory.iter().position(|&item| item == Item::Key) {
            // Убираем использованный ключ
            self.inventory.remove(index);

            // Открываем дверь через IndexMut
            self.level[(x as usize, y as usize)] = Block::OpenDoor;
            true
        } else {
            false
        }
    }

// ДОБАВЛЕНО: 09.12.26 проверка наличия ключа текущего этажа
pub fn has_exit_key(&self) -> bool {
    self.inventory.contains(&Item::ExitKey(self.level.number))
}

// ДОБАВЛЕНО: 09.12.26 открытие выхода ключом текущего уровня
pub fn unlock_exit_ahead(&mut self) -> bool {
    let (x, y) = self.cell_at(1, 0);

    // Проверяем, находится ли перед игроком запертый выход
    // ИСПРАВЛЕНО: 09.12.26 можно открыть обычный выход или правильную дверь головоломки
    let block = self.block_ahead();
    
    if block != Block::LockedExit && block != Block::PuzzleDoor(1) {
        return false;
    }

    // Ключ должен подходить к текущему уровню
    let key = Item::ExitKey(self.level.number);

    // Ищем нужный ключ в инвентаре
    if let Some(index) = self.inventory.iter().position(|&item| item == key) {
        self.inventory.remove(index);

        // Запертый выход становится доступным для прохода
        self.level[(x as usize, y as usize)] = Block::Exit;
        true
    } else {
        false
    }
}

    // Поворот направо
    pub fn turn_right(&mut self) {
        self.direction = match self.direction {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        };
    }

    // Поворот налево
    pub fn turn_left(&mut self) {
        self.direction = match self.direction {
            Direction::North => Direction::West,
            Direction::West => Direction::South,
            Direction::South => Direction::East,
            Direction::East => Direction::North,
        };
    }

    // !!!! Название направления для вывода
    // ИСПРАВЛЕНО: 07.12.26 название выводится через Display
    pub fn direction(&self) -> Direction {
        self.direction
    }

    // Символ игрока на карте
    pub fn symbol(&self) -> char {
        match self.direction {
            Direction::North => '^',
            Direction::East => '>',
            Direction::South => 'v',
            Direction::West => '<',
        }
    }
    // ДОБАВЛЕНО: 08.12.26 добавление найденного предмета в инвентарь
    pub fn add_item(&mut self, item: Item) {
        self.inventory.push(item);
    }

    // ДОБАВЛЕНО: 08.12.26 просмотр инвентаря игрока
    pub fn inventory(&self) -> &[Item] {
        &self.inventory
    }

    // ДОБАВЛЕНО: 14.12.26 добавление события в журнал
    pub fn add_event(&mut self, message: &str, color: &'static str) {
        self.events.push((message.to_string(), color));
        
        if self.events.len() > 3 {
            self.events.remove(0);
        }
    }
    
    // Получение последних событий
    pub fn events(&self) -> &[(String, &'static str)] {
        &self.events
    }

    // ДОБАВЛЕНО: 14.12.26 Получение текущего здоровья игрока
    pub fn health(&self) -> usize {
        self.health
    }

    // ДОБАВЛЕНО: 14.12.26 экипировка оружия
    pub fn equip_weapon(&mut self, weapon: Item) {
        self.weapon = Some(weapon);
        self.weapon_drawn = true;
    }
    
    // Получение оружия в руках
    pub fn weapon(&self) -> Option<Item> {
        if self.weapon_drawn {
            
            self.weapon
        } else {
            None
        }
    }
    
    // ДОБАВЛЕНО: 14.12.26 достать или убрать оружие
    pub fn toggle_weapon(&mut self) -> Option<bool> {
        if self.weapon.is_none() {
            return None;
        }

        self.weapon_drawn = !self.weapon_drawn;
        Some(self.weapon_drawn)
    }

    // ДОБАВЛЕНО: 15.12.26 движение и атака монстров
    // ИСПРАВЛЕНО: 15.12.26 патрулирование и преследование монстров
    pub fn update_monsters(&mut self) {
        
        // Тень первого уровня остаётся неподвижной
        if self.level.number == 1 {
            return;
        }
        
        for index in 0..self.level.monsters.len() {
            let monster = &self.level.monsters[index];
            if monster.health == 0 {
                continue;
            }

            // ДОБАВЛЕНО: 16.12.26 спокойный призрак не нападает первым
            // ИСПРАВЛЕНО: 17.12.26 мирные существа не преследуют игрока
            if monster.kind == crate::monster::MonsterKind::Ghost
            || monster.kind == crate::monster::MonsterKind::DisguisedImpostor
            {
                continue;
            }

            let name = monster.name;
            let damage = monster.damage.min(self.health);
            let was_chasing = monster.chasing;

            // После обнаружения игрока увеличиваем дальность поиска
            let range = if was_chasing { 6 } else { 3 };

            let next = crate::monster::chase_step(
                &self.level,
                monster,
                (self.x, self.y),
                range,
            );
            
            if let Some((x, y)) = next {
                self.level.monsters[index].chasing = true;
                self.level.monsters[index].lost_turns = 0;
                
                // ИСПРАВЛЕНО: 16.12.26 реакции монстров при обнаружении игрока
                if !was_chasing {
                    match self.level.number {
                        2 => self.add_event(
                            "Оборотень: Р-р-р... Я чую тебя!",
                            "91",
                        ),
                        3 => self.add_event(
                            "Раздаётся хриплое рычание заражённого пса...",
                            "91",
                        ),
                        _ => {}
                    }
                }
                // Если следующая клетка занята игроком, атакуем
                if x == self.x && y == self.y {
                    self.take_damage(damage);
                    self.add_event(
                        &format!("{} атакует! Вы потеряли {} HP.", name, damage),
                        "91",
                    );
                    
                    if self.health == 0 {
                        break;
                    }
                } else {

                    // ИСПРАВЛЕНО: 16.12.26 монстры задерживаются перед дверью
                    if (self.level.number == 2 || self.level.number == 3)

                    && self.level.get_block(x as isize, y as isize) == Block::OpenDoor
                    && !self.level.monsters[index].door_waited
                    {
                        self.level.monsters[index].door_waited = true;
                        self.add_event(
                            "За спиной слышится тяжёлое дыхание...",
                            "91",
                        );
                        continue;
                    }

    // Монстр делает один шаг к игроку
    self.level.monsters[index].door_waited = false;
    self.level.monsters[index].x = x;
    self.level.monsters[index].y = y;
}
            } else {
                self.level.monsters[index].door_waited = false;
                // Оборотень пытается найти потерянного игрока
                if self.level.number == 2 && was_chasing {
                    self.level.monsters[index].lost_turns += 1;
                    match self.level.monsters[index].lost_turns {
                        1 => {
                            self.add_event(
                                "Оборотень: Р-р-р... Куда ты спрятался?",
                                "91",
                            );
                            continue;
                        }
                        
                        2 => {
                            self.add_event(
                                "Оборотень: Я всё равно тебя найду...",
                                "91",
                            );
                            continue;
                        }
                        
                        _ => {
                            self.add_event(
                                "Тяжёлые шаги постепенно стихают...",
                                "90",
                            );
                        }
                    }
                }
                
                // Монстр прекращает преследование
                self.level.monsters[index].chasing = false;
                self.level.monsters[index].lost_turns = 0;
                
                // ИСПРАВЛЕНО: 16.12.26 патрулирование оборотня и заражённого пса
                if self.level.number == 2 || self.level.number == 3 {
                    self.patrol_monster(index);
                }
            }
        }
    }

    // ДОБАВЛЕНО: 15.12.26 патрулирование монстра
    fn patrol_monster(&mut self, index: usize) {
        let monster = &self.level.monsters[index];
        let x = monster.x as isize;
        let y = monster.y as isize;
        
        // Восток, юг, запад, север
        let directions = [(1, 0), (0, -1), (-1, 0), (0, 1)];
        for offset in 0..4 {
            let direction = (monster.patrol_direction + offset) % 4;
            let (dx, dy) = directions[direction];
            let nx = x + dx;
            let ny = y + dy;
            
            // Ищем свободную клетку для патрулирования
            if self.level.get_block(nx, ny) == Block::Floor
            && self.level.monster_index(nx, ny).is_none()
            && (nx, ny) != (self.x as isize, self.y as isize)
            {
                self.level.monsters[index].x = nx as usize;
                self.level.monsters[index].y = ny as usize;
                self.level.monsters[index].patrol_direction = direction;
                break;
            }
        }
    }

    // ДОБАВЛЕНО: 14.12.26 атака монстра перед игроком
    pub fn attack(&mut self) {
        // Проверяем, есть ли оружие в руках
        let weapon = match self.weapon() {
            Some(weapon) => weapon,
            None => {
                self.add_event("Сначала достаньте оружие!", "93");
                return;
            }
        };

        // Ищем монстра прямо перед игроком
        let (x, y) = self.cell_at(1, 0);

        let index = match self.level.monster_index(x, y) {
            Some(index) => index,
            None => {
                self.add_event("Перед вами нет монстра.", "0");
                return;
            }
        };

        // ДОБАВЛЕНО: 17.12.26 собака пока не проявляет агрессии
        if self.level.monsters[index].kind == crate::monster::MonsterKind::DisguisedImpostor {
            self.add_event(
                "Собака не проявляет агрессии.",
                "93",
            );
            return;
        }

        // ДОБАВЛЕНО: 16.12.26 призрак становится враждебным при нападении
        if self.level.monsters[index].kind == crate::monster::MonsterKind::Ghost {
            self.level.monsters[index].kind = crate::monster::MonsterKind::AngryGhost;
            self.add_event("Призрачный страж стал враждебным!", "91");
        }

        // Наносим монстру урон
        let monster = &mut self.level.monsters[index];
        let damage = weapon.damage().min(monster.health);
        
        monster.health = monster.health.saturating_sub(damage);
        
        let name = monster.name;
        let health = monster.health;
        let enemy_damage = monster.damage;
        
        self.add_event(
            &format!("Вы нанесли монстру {} урон: {}!", name, damage),
            "93",
        );
        
        // Проверяем, выжил ли монстр
        if health == 0 {
            self.add_event(
                &format!("Монстр {} повержен!", name),
                "92",
            );
        } else {
            // Ответная атака монстра
            self.take_damage(enemy_damage);
            
            self.add_event(
                &format!("Монстр {} атакует! Вы потеряли {} HP.", name, enemy_damage),
                "91",
            );
        }
    }
    
    // ДОБАВЛЕНО: 14.12.26 получение урона игроком
    pub fn take_damage(&mut self, damage: usize) {
        self.health = self.health.saturating_sub(damage);
    }

    // ДОБАВЛЕНО: 17.12.26 использование косточки для Бони
    pub fn take_bone(&mut self) -> bool {
        if let Some(index) = self.inventory.iter()
        .position(|item| *item == Item::Bone)
        {
            self.inventory.remove(index);
            true
        } else {
            false
        }
    }

    // ДОБАВЛЕНО: 14.12.26 восстановление здоровья аптечкой
    pub fn use_medkit(&mut self, index: usize) -> bool {
        if self.health == MAX_HEALTH {
            return false;
        }
        
        if self.inventory.get(index) != Some(&Item::Medkit) {
            return false;
        }
        
        self.health = (self.health + 2).min(MAX_HEALTH);
        self.inventory.remove(index);
    true
}

    // ДОБАВЛЕНО: 15.12.26 выбрасывание предмета из инвентаря
    pub fn drop_item(&mut self, index: usize) {
        let item = match self.inventory.get(index) {
            Some(item) => *item,
            None => {
                self.add_event("Предмета с таким номером нет.", "93");
                return;
            }
        };
        // Проверяем, свободна ли клетка
        if !self.level.drop_item(self.x, self.y, item) {
            self.add_event("На полу уже лежит предмет!", "93");
            return;
        }
        
        self.inventory.remove(index);

        // Если выбросили экипированное оружие, убираем его из рук
        if self.weapon == Some(item) {
            self.weapon = None;
            self.weapon_drawn = false;
        }
        
        self.add_event(
            &format!("Вы выбросили: {}.", item),
            "93",
        );
    }

    // ДОБАВЛЕНО: 08.12.26 подбор предмета в текущей клетке игрока
    pub fn pick_item(&mut self) -> Option<Item> {
        let item = self.level.take_item(self.x, self.y)?;
        self.add_item(item);
        Some(item)
    }
    
    // ДОБАВЛЕНО: 08.12.26 открытие сундука перед игроком
    pub fn open_chest_ahead(&mut self) -> Option<Item> {
        let (x, y) = self.cell_at(1, 0);

        match self.block_ahead() {
            Block::Chest(item) => {
                self.level[(x as usize, y as usize)] = Block::OpenChest;
                self.add_item(item);
                Some(item)
            }
            _ => None,
        }
    }
}
