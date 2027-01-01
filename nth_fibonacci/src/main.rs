use std::io;

fn main() {
    let n = read_number("Enter element you want to compute up to 186:");
    if n <= 1 {
        return println!("{n}");
    }

    let mut previous_second = 0;
    let mut previous_first = 1;
    let mut current: u128;

    for _ in 2..=n {
        current = previous_first + previous_second;
        previous_second = previous_first;
        previous_first = current;
    }
    println!("{previous_first}");
}
fn read_number(prompt: &str) -> u128 {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read");

    input
        .trim()
        .parse()
        .expect("please enter a valid positive number")
}
