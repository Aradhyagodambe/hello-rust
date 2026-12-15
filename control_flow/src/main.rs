fn main() {
    let number: u8 = 100;
    one_condition(number);
    multiple_conditions(number);
    condition_in_statement();
}

fn one_condition(number: u8){
    // the condition must be bool and no other type
    if number != 0 {
        println!("The number {number} is greater!");
    } else {
        println!("The number is zero!");
    }
}

fn multiple_conditions(number: u8){
    if number.is_multiple_of(4) {
        println!("number is divisible by 4");
    } else if number.is_multiple_of(3) {
        println!("number is divisible by 3");
    }else if number.is_multiple_of(2) {
        println!("number is divisible by 2");
    }else {
        println!("number is not divisible by 4, 3, 2");
    }
}

fn condition_in_statement(){
    let bit_state = true;
    let bit = if bit_state {1} else {0};// both if and else should have same type value in {}
    println!("The bit state is {bit}")
}