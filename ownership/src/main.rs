//! Rust Ownership Fundamentals
//!
//! Demonstrates core ownership concepts in Rust: variable scope, heap vs. stack
//! allocation, move semantics, `Clone` vs. `Copy`, and ownership transfer across
//! function boundaries.

fn main() {
    println!("=== 1. Scope and Allocation ===");
    demonstrate_scope_and_allocation();

    println!("\n=== 2. Move Semantics ===");
    demonstrate_move_semantics();

    println!("\n=== 3. Reassignment and Drop ===");
    demonstrate_reassignment_and_drop();

    println!("\n=== 4. Clone (Heap) vs. Copy (Stack) ===");
    demonstrate_clone_and_copy();

    println!("\n=== 5. Ownership in Functions ===");
    demonstrate_ownership_in_functions();

    println!("\n=== 6. Return Values and Ownership ===");
    demonstrate_return_values_and_scope();

    println!("\n=== 7. Returning Ownership via Tuples ===");
    demonstrate_returning_multiple_values();
}

/// Shows how stack-allocated string literals and heap-allocated `String` values
/// behave across block scopes, and how `String` memory is automatically freed.
fn demonstrate_scope_and_allocation() {
    // String literals are immutable and hardcoded into the binary.
    {
        let literal = "hello";
        println!("String literal in scope: {literal}");
    } // `literal` goes out of scope here.

    // `String` allocates memory on the heap and automatically calls `drop`
    // when its owner leaves scope.
    {
        let heap_string = String::from("hello");
        println!("Heap String in scope: {heap_string}");
    } // `heap_string` is dropped and its heap memory is freed here.

    let mut greeting = String::from("hello");
    greeting.push_str(", world!");
    println!("Mutated String: {greeting}");
}

/// Demonstrates move semantics for heap-allocated data.
///
/// A `String` consists of a stack-stored pointer, length, and capacity pointing
/// to heap data. Assigning `s1` to `s2` copies only the stack metadata and
/// invalidates `s1` to prevent a double-free error.
fn demonstrate_move_semantics() {
    let s1 = String::from("hello");
    let s2 = s1; // Ownership moves from `s1` to `s2` (not a shallow copy).

    // `s1` is no longer valid here; attempting to print `s1` will not compile.
    println!("Moved value (s2): {s2}");
}

/// Shows that reassigning a variable immediately drops the previous heap value.
fn demonstrate_reassignment_and_drop() {
    let mut s = String::from("hello");
    println!("Before reassignment: {s}");

    // Nothing refers to "hello" anymore, so Rust immediately drops and frees it.
    s = String::from("ahoy");
    println!("After reassignment: {s}, world!");
}

/// Contrasts explicit heap cloning (`Clone`) with implicit stack copying (`Copy`).
fn demonstrate_clone_and_copy() {
    // Deep-copies both stack metadata and heap data.
    let s1 = String::from("hello");
    let s2 = s1.clone();
    println!("Cloned heap data: s1 = {s1}, s2 = {s2}");

    // Fixed-size stack types like `i32` implement the `Copy` trait,
    // so assigning `x` to `y` duplicates the value without invalidating `x`.
    let x = 5;
    let y = x;
    println!("Copied stack data: x = {x}, y = {y}");
}

/// Demonstrates how passing values to functions either moves or copies them.
fn demonstrate_ownership_in_functions() {
    let s = String::from("hello");
    takes_ownership(s); // `s` moves into the function and is invalid afterward.

    let x = 5;
    makes_copy(x); // `i32` implements `Copy`, so `x` remains usable afterward.
    println!("`x` is still valid after makes_copy: {x}");
}

fn takes_ownership(some_string: String) {
    println!("Took ownership of: {some_string}");
} // `some_string` goes out of scope and `drop` frees its memory.

fn makes_copy(some_integer: i32) {
    println!("Received copy of: {some_integer}");
}

/// Shows how functions can transfer ownership back to the caller via return values.
fn demonstrate_return_values_and_scope() {
    let s1 = gives_ownership();
    let s2 = String::from("hello");
    let s3 = takes_and_gives_back(s2); // `s2` moves in; ownership returns to `s3`.

    println!("Owned after return: s1 = {s1}, s3 = {s3}");
} // `s3` and `s1` are dropped here; `s2` was moved, so nothing happens for it.

fn gives_ownership() -> String {
    String::from("yours")
}

fn takes_and_gives_back(a_string: String) -> String {
    a_string
}

/// Demonstrates returning a moved value alongside computed data using a tuple.
/// (In idiomatic Rust, borrowing via `&String` or `&str` is preferred for this.)
fn demonstrate_returning_multiple_values() {
    let s1 = String::from("hello");
    let (s2, len) = calculate_length(s1);

    println!("The length of '{s2}' is {len}.");
}

fn calculate_length(s: String) -> (String, usize) {
    let length = s.len();
    (s, length)
}
