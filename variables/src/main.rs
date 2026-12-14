fn main() {
    let x = 5;
    println!("x is {x}");

    let x = x + 1;
    println!("add one to x {x}");

    {
        let x = x * 2;
        println!("x tows are {x}");
    }

    const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    println!("three hours is {THREE_HOURS_IN_SECONDS}s");

    let spaces = "    ";
    let spaces = spaces.len();
    println!("{spaces}");
}
