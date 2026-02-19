use std::io;
use rand::Rng;
use std::fs::File;
use std::io::Write;

const ITERATION_LIMIT: u8 = 100;

fn main() {
    let res =  loop {
        println!("Podaj liczbę.");

        let mut x = String::new();

        io::stdin()
            .read_line(&mut x)
            .expect("Failed to read line");

        let  mut x: u64 = match x.trim().parse() {
            Ok(num) => num,
            Err(_) => break true,
        };
        if x == 0 {
            break false;
        };

        let rand_num = rand::thread_rng().gen_range(0..=5);
        x += rand_num;
        println!("{x}");

        let powers_of_x = powers(x);

        let collatz_checked = check_collatz(powers_of_x);

        let mut file = File::create("xyz.txt").expect("File creation error");

        let text = collatz_checked.iter()
            .map(|n| n.to_string())
            .collect::<Vec<String>>()
            .join(", ");

        file.write_all(text.as_bytes()).expect("Write to file error");

    };
    if res {
        println!("Pętla zakończona z woli użytkownika");
    }
    else {
        println!("Pętla zakończona z powodu błędu")
    }
    let (succes, number) = tuple();

    if succes {
        println!("Dwie liczby równe {number}");
    }
    else {
        println!("Dwie liczby nierówne po {number} iteracji");
    }
}

fn powers(x: u64) -> [u64; 10] {
    let mut result = [x; 10];
    result[0] = 1;
    for i  in 1..10 {
        result[i] = result[i-1] * x;
    }
    result
}

fn check_collatz(powers: [u64;10] ) -> [bool; 10]  {
    let mut result = [false; 10];
    for i in 0..10 {
        result[i] = check_single_collatz(powers[i]);
    }
    result
}

fn check_single_collatz(mut x: u64) -> bool {
    let mut iterations = 0;
    while iterations < ITERATION_LIMIT {

        if x == 1 {
            return true;
        }
        if x.is_multiple_of(2) {
            x /= 2;
        }
        else {
            x = 3 * x + 1;
        }
        iterations += 1;
    }
    false
}
fn tuple() -> (bool,u8) {
    let iterations_limit: u8 = 30;
    let mut iterations: u8 = 0;
    let mut x: u8 = rand::thread_rng().gen_range(0..50);
    let mut y: u8 = rand::thread_rng().gen_range(50..=100);
    'outer_loop: loop {
        loop {
            iterations += 1;
            if iterations == iterations_limit {
                return (false, iterations)
            }
            y -=1;
            if x == y {
                break 'outer_loop;
            };
            if y.is_multiple_of(2) {
                break;
            }
        }
        x += 1;
    }
    (true, x)
}