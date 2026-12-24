// Regular (named-field) struct: groups related values under named fields so
// callers access them by name instead of positional tuple indices.
struct User {
    active: bool,
    username: String, // Owned heap allocation; affects moves during struct update.
    email: String,
    sign_in_count: u64, // Implements Copy, so it is duplicated rather than moved.
}

// Tuple structs: distinct types with positional fields (no field names).
// `Color` and `Point` are not interchangeable even though both wrap `(i32, i32, i32)`.
struct Color(i32, i32, i32);
struct Point(i32, i32, i32);

// Unit-like struct: holds no fields; useful as a marker or trait target.
struct AlwaysEqual;

// Opt in to `Debug` with an outer attribute so `Rectangle` can be printed with
// `{:?}`, `{:#?}`, and `dbg!`. Structs do not implement `Display` by default
// because Rust cannot guess end-user formatting choices (commas, braces, fields).
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

fn main() {
    // Unit-like struct instantiation requires neither braces nor parentheses.
    let subject = AlwaysEqual;

    // `mut` applies to the entire binding; Rust does not support per-field mutability.
    // Field order during instantiation does not need to match the definition.
    let mut user1 = User {
        active: true,
        username: String::from("someusername123"),
        email: String::from("someone@example.com"),
        sign_in_count: 1,
    };

    // Dot notation reads or mutates fields on a mutable instance.
    user1.email = String::from("anotheremail@example.com");

    // Concept added from context: struct update syntax (`..`) reuses remaining
    // fields from an existing instance. Because `user1.username` is a `String`
    // (not `Copy`), using `..user1` moves `username` out of `user1`, so we
    // print `user1` before this move and only read `user1`'s remaining fields after.
    println!(
        "user1 before update: active={}, username={}, email={}, sign_in_count={}",
        user1.active, user1.username, user1.email, user1.sign_in_count
    );

    let user3 = User {
        email: String::from("user3@example.com"),
        ..user1
    };

    // Distinct tuple struct instances.
    let black = Color(0, 0, 0);
    let origin = Point(0, 0, 0);

    // Construct a second user via `build_user` (which uses field init shorthand).
    let user2 = build_user(String::from("user2@example.com"), String::from("user2name"));

    // Use all structs and fields so `rustc` emits no dead-code warnings.
    println!(
        "subject is AlwaysEqual: {}",
        std::mem::size_of_val(&subject) == 0
    );
    println!(
        "user1 after update (non-moved fields): active={}, email={}, sign_in_count={}",
        user1.active, user1.email, user1.sign_in_count
    );
    println!("user2: username={}, email={}", user2.username, user2.email);
    println!(
        "user3: active={}, username={}, email={}, sign_in_count={}",
        user3.active, user3.username, user3.email, user3.sign_in_count
    );
    println!("black: ({}, {}, {})", black.0, black.1, black.2);

    // Destructure `origin` to consume all of its fields.
    let Point(x, y, z) = origin;
    println!("origin: ({x}, {y}, {z})");

    // Concept added from context: `dbg!` takes ownership of an expression,
    // prints file/line/value to `stderr`, and returns ownership so it can wrap
    // field initializers inline.
    let scale = 2;
    let rect1 = Rectangle {
        width: dbg!(30 * scale),
        height: 50,
    };

    // Concept added from context: debug formatting (`{:?}` compact, `{:#?}`
    // pretty-printed) and `dbg!(&rect1)` to inspect without moving `rect1`.
    println!("rect1 compact debug: {rect1:?}");
    println!("rect1 pretty debug:\n{rect1:#?}");
    dbg!(&rect1);

    // Pass `&rect1` (an immutable borrow) so `main` keeps ownership of `rect1`.
    // Note from the book's next section: this free function can later be refactored
    // into an `impl Rectangle { fn area(&self) -> u32 { ... } }` method.
    println!(
        "The area of the rectangle is {} square pixels.",
        area(&rect1)
    );
}

fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        // Field init shorthand: avoids repeating `username: username`.
        username,
        email,
        sign_in_count: 1,
    }
}

// Borrowing `&Rectangle` avoids transferring ownership; reading `.width` and
// `.height` on a borrowed struct does not move those fields.
fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
