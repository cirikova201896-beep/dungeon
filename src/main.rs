use std::io;

fn main() {

    println!("ПОДЗЕМЕЛЬЕ");

    // пункт 3  координаты
    let mut x = 0;
    let mut y = 0;
    let mut r = 0;

    // пункт 1 ввод и вывод
    loop {
        println!("Нажмите W, A, S, D — движение");
        println!("Вгляд/Направление: R — направо, L — налево, F — прямо");

        let mut command = String::new();

        io::stdin()
            .read_line(&mut command)
            .expect("Ошибка ввода");

        // пункт 2  клавиши
        let command = command.trim();

        match command {

            "W" | "w" => {
                if r == 0 {
                    y += 1;
                } else if r == 1 {
                    x += 1;
                } else if r == 2 {
                    y -= 1;
                } else if r == 3 {
                    x -= 1;
                }

                println!("Вы идёте вперёд!");
            }

            "S" | "s" => {
                if r == 0 {
                    y -= 1;
                } else if r == 1 {
                    x -= 1;
                } else if r == 2 {
                    y += 1;
                } else if r == 3 {
                    x += 1;
                }

                println!("Вы идёте назад!");
            }

            "A" | "a" => {
                if r == 0 {
                    x -= 1;
                } else if r == 1 {
                    y += 1;
                } else if r == 2 {
                    x += 1;
                } else if r == 3 {
                    y -= 1;
                }

                println!("Вы идёте влево!");
            }

            "D" | "d" => {
                if r == 0 {
                    x += 1;
                } else if r == 1 {
                    y -= 1;
                } else if r == 2 {
                    x -= 1;
                } else if r == 3 {
                    y += 1;
                }

                println!("Вы идёте вправо!");
            }

            // посмотреть направо
            "R" | "r" => {
                r += 1;

                if r == 4 {
                    r = 0;
                }

                println!("Вы посмотрели направо!");
            }

            // посмотреть налево
            "L" | "l" => {
                if r == 0 {
                    r = 3;
                } else {
                    r -= 1;
                }

                println!("Вы посмотрели налево!");
            }

            // посмотреть прямо
            "F" | "f" => {
                r = 0;

                println!("Вы посмотрели прямо!");
            }

            _ => println!("Ошибка"),
        }

        println!("Координаты: X = {}, Y = {}, R = {}", x, y, r);
    }
}