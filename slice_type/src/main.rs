fn main() {
    // Owned heap string (`String`). Passing `&s` coerces to `&str` via deref.
    let s = String::from("hello, world!");

    // Borrows `s` immutably for the lifetime of `word`.
    let word = first_word(&s);
    println!("the first word is {word}");

    // Shadowing reuses the binding name `word` for the second slice.
    let word = second_word(&s);
    println!("the second word is {word}");

    // Uncommenting `s.clear()` fails to compile (E0502) if `word` is still
    // used afterward, because `clear` needs `&mut self` while `word` holds an
    // active immutable borrow of `s`.
    // s.clear(); // error!

    array_slice();
}

/// Returns the slice before the first ASCII space, or the full slice if none exists.
fn first_word(s: &str) -> &str {
    // View UTF-8 text as raw bytes so we can scan for `b' '` with indices.
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            // Exclusive end `i` omits the space itself.
            return &s[0..i];
        }
    }

    // Full-range shorthand equivalent to `&s[0..s.len()]`.
    s //&s[..] will be redundant slicing of the whole range
}

/// Returns the slice after the first ASCII space (skipping the space itself).
///
/// Baseline note: returning `&s[i..]` kept the leading `' '`; using `i + 1`
/// matches the expected `"world!"` output for `"hello, world!"`.
fn second_word(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            // Advance past the space byte; safe here because `' '` is 1 ASCII byte.
            return &s[i + 1..];
        }
    }

    s //&s[..] will be redundant slicing of the whole range
}

/// Demonstrates non-string slices (`&[i32]`) over a fixed-size array.
fn array_slice() {
    let a = [1, 2, 3, 4, 5, 6, 7, 8, 9, 0];

    // Full slice borrows all elements as `&[i32]` without copying.
    let slice = &a[..];

    assert_eq!(slice, &[1, 2, 3, 4, 5, 6, 7, 8, 9, 0]);
}
