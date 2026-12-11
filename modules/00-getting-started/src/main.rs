//! Your very first Rust program.
//!
//! Run it from the repository root:
//!
//! ```text
//! cargo run -p m00_getting_started
//! cargo run -p m00_getting_started -- Ada
//! ```

fn main() {
    // `std::env::args()` yields the program name first, then user arguments.
    let name = std::env::args().nth(1).unwrap_or_else(|| "world".to_string());
    println!("Hello, {name}! Welcome to the Rust course.");
}
