// Regular (named-field) struct: groups related values under named fields
// so you access them by name rather than positional order.
#[allow(dead_code)] // Silences unused-field/struct warnings while learning.
struct User {
    active: bool,
    username: String, // Owned String (heap-allocated), which affects moves during struct update
    email: String,
    sign_in_count: u64, // Copy type (stack-allocated)
}

// Tuple structs: distinct types with positional fields (no field names).
// Color and Point are NOT interchangeable even though both hold (i32, i32, i32).
#[allow(dead_code)]
struct Color(i32, i32, i32);

#[allow(dead_code)]
struct Point(i32, i32, i32);

// Unit-like struct: no fields; useful when you need a type for traits/markers
// without storing data.
struct AlwaysEqual;

fn main() {
    // Instantiating a unit-like struct (no braces or parentheses needed).
    let subject = AlwaysEqual;

    // Instantiating a User struct: field order does not have to match the definition.
    // `mut` applies to the entire instance; Rust does not support per-field mutability.
    let mut user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    // Dot notation reads or mutates a field on a mutable instance.
    user1.email = String::from("anotheremail@example.com");

    // Instantiating tuple structs as distinct types.
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    // Build a second user using `build_user` so the function is actually used.
    let user2 = build_user(
        String::from("user2@example.com"),
        String::from("user2name"),
    );

    // Read the fields/values so `rustc` sees them as actively used.
    println!(
        "subject is AlwaysEqual: {:?}",
        std::mem::size_of_val(&subject) == 0
    );
    println!(
        "user1: active={}, username={}, email={}, sign_in_count={}",
        user1.active, user1.username, user1.email, user1.sign_in_count
    );
    println!("user2: {}", user2.email);
    println!("black: ({}, {}, {})", black.0, black.1, black.2);

    // Destructure `origin` to use its values without `#[allow(dead_code)]` on the binding.
    let Point(x, y, z) = origin;
    println!("origin: ({x}, {y}, {z})");
}

// Constructs and implicitly returns a User from the final expression (no semicolon).
fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        // Field init shorthand: `username` expands to `username: username`
        // because the parameter and field share the same name.
        username,
        email,
        sign_in_count: 1,
    }
}