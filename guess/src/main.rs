use std::cmp::Ordering;
use std::io;

use rand::prelude::*;

fn main() {
    println!("guess the number");

    let secret_number = rand::rng().random_range(1..=100);

    loop {
        println!("input your guess");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("faild to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        println!("you guessed:{guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("too small"),
            Ordering::Greater => println!("too big"),
            Ordering::Equal => {
                println!("you win");
                break;
            }
        }
    }
}
