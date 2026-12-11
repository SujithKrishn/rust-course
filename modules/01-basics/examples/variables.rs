//! Mutability, shadowing and constants.

const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    // Immutable by default.
    let x = 5;
    println!("x = {x}");

    // Opt in to mutation.
    let mut counter = 0;
    counter += 1;
    counter *= 10;
    println!("counter = {counter}");

    // Shadowing creates a new binding, and may change the type.
    let spaces = "   ";
    let spaces = spaces.len();
    println!("spaces = {spaces}");

    // Shadowing inside a block only lasts for that block.
    let value = 1;
    {
        let value = value * 100;
        println!("inner value = {value}");
    }
    println!("outer value = {value}");

    println!("one hour = {SECONDS_PER_HOUR} seconds");
}
