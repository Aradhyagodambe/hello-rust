use std::io;

enum Unit {
    Celsius,
    Fahrenheit,
    Kelvin,
}

fn main() {
    let value = read_number("Enter temperature value:");
    let from = read_unit("Enter unit (C, F, or K):");

    match from {
        Unit::Celsius => {
            println!("Fahrenheit: {:.2} °F", celsius_to_fahrenheit(value));
            println!("Kelvin: {:.2} K", celsius_to_kelvin(value));
        }
        Unit::Fahrenheit => {
            let c = fahrenheit_to_celsius(value);
            println!("Celsius: {:.2} °C", c);
            println!("Kelvin: {:.2} K", celsius_to_kelvin(c));
        }
        Unit::Kelvin => {
            let c = kelvin_to_celsius(value);
            println!("Celsius: {:.2} °C", c);
            println!("Fahrenheit: {:.2} °F", celsius_to_fahrenheit(c));
        }
    }
}

fn read_number(prompt: &str) -> f64 {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read");

    input.trim().parse().expect("please enter a valid number")
}

fn read_unit(prompt: &str) -> Unit {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed to read");

    match input.trim().to_uppercase().as_str() {
        "C" => Unit::Celsius,
        "F" => Unit::Fahrenheit,
        "K" => Unit::Kelvin,
        _ => panic!("invalid unit! please enter C, F, or K."),
    }
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    (c * 9.0 / 5.0) + 32.0
}
fn celsius_to_kelvin(c: f64) -> f64 {
    c + 273.15
}
fn kelvin_to_celsius(k: f64) -> f64 {
    k - 273.15
}
fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}
