fn main() {
    let number: u8 = 100;
    one_condition(number);
    multiple_conditions(number);
    condition_in_statement();
    first_loop();
    second_loop();
    third_loop();
}

fn one_condition(number: u8) {
    // the condition must be bool and no other type
    if number != 0 {
        println!("The number {number} is greater!");
    } else {
        println!("The number is zero!");
    }
}

fn multiple_conditions(number: u8) {
    if number.is_multiple_of(4) {
        println!("number is divisible by 4");
    } else if number.is_multiple_of(3) {
        println!("number is divisible by 3");
    } else if number.is_multiple_of(2) {
        println!("number is divisible by 2");
    } else {
        println!("number is not divisible by 4, 3, 2");
    }
}

fn condition_in_statement() {
    let bit_state = true;
    let bit = if bit_state { 1 } else { 0 }; // both if and else should have same type value in {}
    println!("The bit state is {bit}")
}

// loop

fn first_loop() {
    let mut counter = 1000;

    let result = loop {
        counter -= 1;
        println!("time remaining {counter}s");
        if counter == 1 {
            break counter - 1;
        }
    };
    println!("time up {result}s DEATH!");

    let mut count = 0;
    'count_up: loop {
        println!("count = {count}");
        let mut remaining = 10;

        loop {
            println!("remaining = {remaining}");
            if remaining == 9 {
                break;
            }
            if count == 2 {
                break 'count_up;
            }
            remaining -= 1;
        }
        count += 1;
    }
    println!("end count {count}");
}

//while loop

fn second_loop() {
    let a = [10, 20, 30, 40, 50];
    let mut idx = 0;

    while idx < 5 {
        println!("the value is {}", a[idx]);

        idx += 1;
    }
}

fn third_loop() {
    let b = [100, 200, 300, 400, 500];

    for ele in b {
        println!("the value is {ele}");
    }

    for count_down in (1..1000).rev() {
        println!("{count_down}");
    }
    println!("LIFT!")
}
