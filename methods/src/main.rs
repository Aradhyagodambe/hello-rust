#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

// `impl` blocks group functions associated with `Rectangle` for organization.
// `&self` shorthand means `self: &Self`, borrowing the instance without taking ownership.
impl Rectangle {
    // Method syntax (`rect.area()`) calls this with an implicit borrow of `self`.
    fn area(&self) -> u32 {
        self.width * self.height
    }
}

// Rust allows multiple `impl` blocks for the same struct, which is valid and
// useful later with generics and traits.
impl Rectangle {
    // Methods can share a name with a field; parentheses distinguish the method
    // call (`rect.width()`) from field access (`rect.width`).
    fn width(&self) -> bool {
        self.width > 0
    }
}

impl Rectangle {
    // Extra parameters follow `self`; borrowing `other` lets the caller keep
    // ownership after the comparison.
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

impl Rectangle {
    // Associated function without `self` acts as a constructor; `Self` aliases
    // `Rectangle` and is called via `Rectangle::square(...)`.
    fn square(size: u32) -> Self {
        Self {
            width: size,
            height: size,
        }
    }
}

fn main() {
    let rect1 = Rectangle {
        width: 30,
        height: 50,
    };

    let rect2 = Rectangle {
        width: 31,
        height: 51,
    };

    let rect3 = Rectangle {
        width: 32,
        height: 52,
    };

    // Rust auto-references/dereferences receivers, so `rect1.area()` works
    // without manual `&` or `->` operators.
    println!(
        "The area of the rectangle is {} square pixels.",
        rect1.area(),
    );

    println!("can rect1 hold rect2?: {}", rect1.can_hold(&rect2));
    println!("can rect1 hold rect3?: {}", rect1.can_hold(&rect3));

    if rect1.width() {
        println!("the rectangle has nonzero width; it is {}", rect1.width);
    }

    // Use the `square` associated function from the last `impl` block.
    let sq = Rectangle::square(20);
    println!("square: {sq:?}, area: {}", sq.area());
}
