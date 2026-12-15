fn main() {
    println!("Hello, world!");

    //calling functions from  main
    another_function();
    function_with_parameter(999);
    function_with_multiple_paraneters(24, 'H');
    statement_and_expression();
    let v = five();
    println!("value if V is {v}");
    let o = plus_one(9);
    println!("the value of o is {o}")
}

fn another_function() {
    println!("another function");
}

fn function_with_parameter(x: i32) {
    println!("the value of x is {x}");
}

fn function_with_multiple_paraneters(value: i32, unit: char) {
    println!("measurement is {value}{unit}");
}

fn statement_and_expression() {
    let y = {
        let t = 3;
        t + 1
    };
    //we can do this and not let t = (let y = 0) because statements do not return values
    //but however can create a new scope block with curly brackets as an expression
    // we can also call a macro its an expression too
    println!("the value of y is {y}");
}

fn five() -> i32 {
    5
}

fn plus_one(o: i32) -> i32 {
    o + 1 // can not use a semicolon o + 1;
}
