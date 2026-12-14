fn main() {
    // integer type
    let i: i8 = 1; // 8 bit signed integer (can also be i16, i32, i64, i128 and isize)
    println!("The value of i is: {i}");

    let u: u8 = 1; // 8 bit unsigned integer (can also be u16, u32, u64, u128 and usize)
    println!("The value of u is: {u}");

    // float type
    let f: f32 = 1.0; // f64 by default
    println!("The value of f is: {f}");

    // numeric operations
    // addition
    let sum = 5 + 10;
    println!("The value of sum is: {sum}");

    // subtraction
    let difference = 95.5 - 4.3;
    println!("The value of difference is: {difference}");

    // multiplication
    let product = 4 * 30;
    println!("The value of product is: {product}");

    // division
    let quotient = 56.7 / 32.2;
    println!("The value of quotient is: {quotient}");

    let truncated = -5 / 3; // Results in -1
    println!("The value of truncated is: {truncated}");

    // remainder
    let remainder = 43 % 5;
    println!("The value of remainder is: {remainder}");

    // boolean type
    let b = true; // can also be defined as b:bool = true/false with explicit type annotation
    println!("The value of b is: {b}");

    // character type
    let c = 'z'; // c: char = 'z' (single quotation)
    println!("The value of c is: {c}");

    // compound type
    let tup: (i32, f64, u8) = (500, 6.4, 1); // tuple
    println!("The value of tup is: {tup:?}");

    let (x, y, z) = tup;

    // get the individual values out of a tuple
    println!("The value of x is: {x}");
    println!("The value of y is: {y}");
    println!("The value of z is: {z}");

    let five_hundred = tup.0;
    println!("The value of five_hundred is: {five_hundred}");

    let six_point_four = tup.1;
    println!("The value of six_point_four is: {six_point_four}");

    let one = tup.2;
    println!("The value of one is: {one}");

    // array type
    let a = [1, 2, 3, 4, 5]; // every element of an array must have the same type
    println!("The value of a is: {a:?}");

    // accessing array elements
    let first = a[0];
    println!("The value of first is: {first}");

    let second = a[1];
    println!("The value of second is: {second}");
}
