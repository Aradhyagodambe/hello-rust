fn main() {
    print_rules();

    // 1. Immutable reference & borrowing (reusing `calculate_length`)
    let s1 = String::from("hello");
    let len = calculate_length(&s1);
    println!("The length of '{s1}' is {len}.");

    // Dereferencing example (`*` is the opposite of `&`)
    let r_len = &len;
    println!("Dereferenced len via *r_len: {}", *r_len);

    // 2. Mutable reference (reusing `change`)
    // Invalid without `mut` / `&mut`:
    //   let s = String::from("hello");
    //   change(&s); // error[E0596]: cannot borrow `*some_string` as mutable, as it is behind a `&` reference
    let mut s = String::from("hello");
    change(&mut s);
    println!("After change(&mut s): {s}");

    // 3. Only ONE mutable reference at a time (scoped with `{}`)
    // Invalid simultaneously:
    //   let r1 = &mut s;
    //   let r2 = &mut s;
    //   println!("{r1}, {r2}"); // error[E0499]: cannot borrow `s` as mutable more than once at a time
    {
        let r1 = &mut s;
        r1.push_str("!");
        println!("Scoped mutable borrow r1: {r1}");
    } // `r1` goes out of scope here.
    let r2 = &mut s;
    println!("Subsequent mutable borrow r2: {r2}");

    // 4. Combining immutable and mutable references (non-overlapping scopes)
    // Invalid if overlapping:
    //   let r1 = &s;
    //   let r2 = &s;
    //   let r3 = &mut s;
    //   println!("{r1}, {r2}, and {r3}"); // error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
    let r1 = &s; // no problem
    let r2 = &s; // no problem
    println!("{r1} and {r2}");
    // Last use of `r1` and `r2` is above, so their borrow scopes end here.

    let r3 = &mut s; // no problem
    r3.push_str("?");
    println!("{r3}");

    // 5. Dangling references prevented (reusing `no_dangle`)
    // Invalid:
    //   fn dangle() -> &String {
    //       let s = String::from("hello");
    //       &s // error[E0106]: missing lifetime specifier (value dropped at end of `dangle`)
    //   }
    let safe_string = no_dangle();
    println!("Returned owned String from no_dangle(): {safe_string}");
}

fn calculate_length(s: &String) -> usize {
    // `s` is a reference to a `String` and does not own it, so it is not dropped here.
    s.len()
}

fn change(some_string: &mut String) {
    some_string.push_str(", world");
}

fn no_dangle() -> String {
    let s = String::from("hello");
    s // Ownership moves out; nothing is deallocated.
}

fn print_rules() {
    println!("Rules of References and Borrowing in Rust:");
    println!("- References (&T) borrow values without taking ownership; * dereferences.");
    println!("- References are immutable by default; mutating &T causes E0596.");
    println!(
        "- At any time, have either ONE &mut T or ANY NUMBER of &T (prevents data races: E0499, E0502)."
    );
    println!("- Reference scopes end at their last use (NLL) or enclosing block.");
    println!(
        "- References must always be valid; returning a local reference causes E0106 (use no_dangle)."
    );
    println!();
}
