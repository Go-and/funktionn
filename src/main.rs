// Функция main - точка входа в программу
fn main() {
    println!("Демонстрация функций в Rust!");
    
    // Вызов простой функции
    greet();
    
    // Вызов функции с параметрами
    let result = add(5, 3);
    println!("Результат сложения: {}", result);
    
    // Работа с владением
    ownership_demo();
    
    // Демонстрация заимствования
    borrowing_demo();
    
    // Использование методов структуры
    let mut user = User::new("Алиса", 25);
    user.introduce();
    user.birthday();
    println!("После дня рождения: {} лет", user.age);
}

// 1. Простая функция без параметров
fn greet() {
    println!("Привет из функции greet!");
}

// 2. Функция с параметрами и возвращаемым значением
fn add(a: i32, b: i32) -> i32 {
    a + b // Возврат значения без точки с запятой (expression-based)
}

// 3. Демонстрация системы владения
fn ownership_demo() {
    let s1 = String::from("hello"); // s1 становится владельцем строки
    let s2 = s1; // Владение перемещается к s2, s1 больше не действительна
    
    // println!("{}", s1); // Это вызвало бы ошибку компиляции!
    println!("s2 = {}", s2);
    
    let s3 = s2.clone(); // Явное клонирование данных
    println!("s2 = {}, s3 = {}", s2, s3);
}

// 4. Демонстрация заимствования (borrowing)
fn borrowing_demo() {
    let s = String::from("test");
    calculate_length(&s); // Передаем ссылку на s
    
    let mut x = 10;
    modify_value(&mut x); // Передаем изменяемую ссылку
    println!("Значение x после изменения: {}", x);
}

fn calculate_length(s: &String) -> usize {
    s.len() // Ссылка позволяет использовать данные без владения
} // Здесь s выходит из области видимости, но так как это ссылка, ничего не удаляется

fn modify_value(n: &mut i32) {
    *n += 1; // Разыменовываем ссылку и изменяем значение
}

// 5. Структура и методы
struct User {
    name: String,
    age: u8,
}

impl User {
    // Конструктор (ассоциированная функция)
    fn new(name: &str, age: u8) -> Self {
        User {
            name: name.to_string(),
            age,
        }
    }
    
    // Метод (получает self в качестве первого параметра)
    fn introduce(&self) {
        println!("Привет, меня зовут {}!", self.name);
    }
    
    // Изменяющий метод
    fn birthday(&mut self) {
        self.age += 1;
        println!("С днем рождения! Теперь мне {} лет.", self.age);
    }
}

// 6. Рекурсивная функция
fn factorial(n: u32) -> u32 {
    if n <= 1 {
        1
    } else {
        n * factorial(n - 1)
    }
}

// 7. Функция с несколькими возвращаемыми значениями через кортеж
fn min_max(values: &[i32]) -> (i32, i32) {
    let mut min = values[0];
    let mut max = values[0];
    
    for &value in values {
        if value < min {
            min = value;
        }
        if value > max {
            max = value;
        }
    }
    
    (min, max)
}

// 8. Функция с обработкой ошибок
fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("Деление на ноль!".to_string())
    } else {
        Ok(a / b)
    }
}




