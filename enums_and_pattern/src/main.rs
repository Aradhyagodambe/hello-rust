// Enums encode a value that is one of a known set of variants (unlike structs,
// which group related fields together). Defined at module scope so `route` can use it.
enum IpAddrKind {
    V4,
    V6,
}

// A single function parameter type can accept any variant of `IpAddrKind`.
fn route(ip_kind: IpAddrKind) {
    match ip_kind {
        IpAddrKind::V4 => println!("Routing IPv4"),
        IpAddrKind::V6 => println!("Routing IPv6"),
    }
}

// Standard-library style pattern: embedding distinct structs inside enum variants.
#[allow(dead_code)]
struct Ipv4Addr {
    octets: [u8; 4],
}

#[allow(dead_code)]
struct Ipv6Addr {
    address: String,
}

#[allow(dead_code)]
enum StdStyleIpAddr {
    V4(Ipv4Addr),
    V6(Ipv6Addr),
}

// `#[derive(Debug)]` lets `{state:?}` format `UsState` inside `value_in_cents`.
#[derive(Debug)]
#[allow(dead_code)]
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

// Listing 6-3 & 6-4: Fixed typo `Nikel` -> `Nickel`; `Quarter` binds a `UsState` value.
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

// `match` compares `coin` against arms in order; unlike `if`, the scrutinee can be any type.
// Short arms return an expression directly; multi-line arms use `{ ... }` with the final
// expression as the return value and an optional trailing comma.
fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");
            1
        }
        Coin::Nickel => 5,
        Coin::Dime => 10,
        // Pattern binding: `state` captures the inner `UsState` value for use in this arm.
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}");
            25
        }
    }
}

// Listing 6-5: `match` on `Option<T>` is exhaustive (E0004 if `None` is omitted),
// forcing explicit handling of absent values instead of `null`.
fn plus_one(x: Option<i32>) -> Option<i32> {
    match x {
        None => None,
        Some(i) => Some(i + 1),
    }
}

// Catch-all helpers for the dice-roll `match` examples.
fn add_fancy_hat() -> &'static str {
    "fancy hat"
}

fn remove_fancy_hat() -> &'static str {
    "no hat"
}

fn move_player(num_spaces: u8) -> u8 {
    num_spaces
}

fn reroll() -> &'static str {
    "reroll"
}

fn main() {
    // Listing 6-2: Variants can hold no data, named fields, tuple data, or multiple values.
    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(i32, i32, i32),
    }

    // Enums support methods via `impl`, just like structs; `self` is the enum instance.
    impl Message {
        fn call(&self) {
            match self {
                Message::Quit => println!("Quit message"),
                Message::Move { x, y } => println!("Move to ({x}, {y})"),
                Message::Write(text) => println!("Write: {text}"),
                Message::ChangeColor(r, g, b) => println!("Color: ({r}, {g}, {b})"),
            }
        }
    }

    let m = Message::Write(String::from("hello"));
    m.call();
    Message::Quit.call();
    Message::Move { x: 10, y: 20 }.call();
    Message::ChangeColor(255, 128, 0).call();

    // Equivalent standalone structs (harder to pass as one unified parameter type).
    struct QuitMessage; // unit struct
    struct MoveMessage {
        x: i32,
        y: i32,
    }
    struct WriteMessage(String); // tuple struct
    struct ChangeColorMessage(i32, i32, i32); // tuple struct

    let quit = QuitMessage;
    let moved = MoveMessage { x: 1, y: 2 };
    let write = WriteMessage(String::from("msg"));
    let color = ChangeColorMessage(0, 0, 0);
    let _ = quit;
    println!(
        "Structs: move=({}, {}), write={}, color=({}, {}, {})",
        moved.x, moved.y, write.0, color.0, color.1, color.2
    );

    // Inner block: Listing 6-1 bundles an enum `kind` and `address` inside a struct.
    {
        struct IpAddr {
            kind: IpAddrKind,
            address: String,
        }

        let home = IpAddr {
            kind: IpAddrKind::V4,
            address: String::from("127.0.0.1"),
        };

        let loopback = IpAddr {
            kind: IpAddrKind::V6,
            address: String::from("::1"),
        };

        route(home.kind);
        println!("home={}, loopback={}", home.address, loopback.address);
    }

    // Variants are namespaced under `::` and share the `IpAddrKind` type.
    let four = IpAddrKind::V4;
    let six = IpAddrKind::V6;
    route(four);
    route(six);
    route(IpAddrKind::V4);
    route(IpAddrKind::V6);

    // Putting data directly into enum variants removes the wrapper struct.
    // Each variant name also acts as a constructor function.
    enum IpAddr {
        V4(u8, u8, u8, u8), // Variants can hold different types/counts of data.
        V6(String),
    }

    let home = IpAddr::V4(127, 0, 0, 1);
    let loopback = IpAddr::V6(String::from("::1"));

    for addr in [home, loopback] {
        match addr {
            IpAddr::V4(a, b, c, d) => println!("V4: {a}.{b}.{c}.{d}"),
            IpAddr::V6(s) => println!("V6: {s}"),
        }
    }

    let std_home = StdStyleIpAddr::V4(Ipv4Addr {
        octets: [192, 168, 1, 1],
    });
    let std_loopback = StdStyleIpAddr::V6(Ipv6Addr {
        address: String::from("::1"),
    });
    for addr in [std_home, std_loopback] {
        match addr {
            StdStyleIpAddr::V4(v4) => println!("Std V4: {:?}", v4.octets),
            StdStyleIpAddr::V6(v6) => println!("Std V6: {}", v6.address),
        }
    }

    // Rust has no `null`; `Option<T>` (already in the prelude) represents Some(T) or None.
    // Type inference works for `Some(...)`, while `None` needs a type annotation.
    let some_number = Some(5); // Option<i32>
    let some_char = Some('e'); // Option<char>
    let absent_number: Option<i32> = None;

    println!(
        "some_number={some_number:?}, some_char={some_char:?}, absent_number={absent_number:?}"
    );

    let x: i8 = 5;
    let y: Option<i8> = Some(5);

    // Compiler error in baseline: `let sum = x + y;` (E0277: cannot add `Option<i8>` to `i8`).
    // You must explicitly handle the `None` case before using the inner `i8`.
    let sum = match y {
        Some(value) => x + value,
        None => x,
    };

    // Alternative shorthand when defaulting absent values: `x + y.unwrap_or(0)`.
    println!("sum = {sum}");

    // Match control flow on `Coin` (fixed `Quarter` spacing and `Nickel` spelling).
    let cents = [
        value_in_cents(Coin::Quarter(UsState::Alaska)),
        value_in_cents(Coin::Quarter(UsState::Alabama)),
        value_in_cents(Coin::Penny),
        value_in_cents(Coin::Nickel),
        value_in_cents(Coin::Dime),
    ];
    println!("cents = {cents:?}");

    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);
    println!("six = {six:?}, none = {none:?}");

    // Catch-all pattern (`other`): binds any unmatched value so it can be passed to `move_player`.
    // Must stay last because `match` arms evaluate top-to-bottom.
    let dice_roll = 9_u8;
    let other_outcome = match dice_roll {
        3 => String::from(add_fancy_hat()),
        7 => String::from(remove_fancy_hat()),
        other => format!("move {}", move_player(other)),
    };

    // Wildcard placeholder (`_`): satisfies exhaustiveness without binding or warning on unused values.
    let wildcard_outcome = match dice_roll {
        3 => add_fancy_hat(),
        7 => remove_fancy_hat(),
        _ => reroll(),
    };

    // Unit arm (`_ => ()`): explicitly does nothing for all remaining cases.
    let unit_outcome: () = match dice_roll {
        3 => {
            let _ = add_fancy_hat();
        }
        7 => {
            let _ = remove_fancy_hat();
        }
        _ => (),
    };

    println!("dice: other={other_outcome}, wildcard={wildcard_outcome}, unit={unit_outcome:?}");
}
