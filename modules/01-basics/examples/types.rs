//! Scalar and compound types, casts, and explicit overflow handling.

fn main() {
    // Integers and floats.
    let big: u64 = 1_000_000_000_000;
    let hex = 0xff;
    let bits = 0b1010_1010u8;
    let pi: f64 = std::f64::consts::PI;
    println!("{big} {hex} {bits} {pi:.4}");

    // `char` is a Unicode scalar value (4 bytes), `&str` is UTF-8 text.
    let crab = '🦀';
    println!(
        "{crab} is {} bytes as a char, {} bytes in a str",
        size_of::<char>(),
        "🦀".len()
    );

    // Casting: `as` never fails, it truncates.
    let n: i32 = 300;
    println!("300 as u8 = {}", n as u8);
    println!("try_from(300) = {:?}", u8::try_from(n));
    println!("try_from(200) = {:?}", u8::try_from(200_i32));
    println!("-1.9 as i32 = {}", -1.9_f64 as i32); // truncates toward zero

    // Overflow policy is explicit with these helpers.
    let max = u8::MAX;
    println!("checked_add    = {:?}", max.checked_add(1));
    println!("wrapping_add   = {}", max.wrapping_add(1));
    println!("saturating_add = {}", max.saturating_add(1));
    println!("overflowing    = {:?}", max.overflowing_add(1));

    // Tuples: fixed size, mixed types, destructurable.
    let person: (&str, u32, bool) = ("Ferris", 12, true);
    let (name, age, likes_rust) = person;
    println!("{name} {age} {likes_rust} / first field = {}", person.0);

    // Arrays: fixed size, same type, bounds checked.
    let squares = [1, 4, 9, 16, 25];
    let zeros = [0u8; 4];
    println!("{squares:?} len={} third={}", squares.len(), squares[2]);
    println!("{zeros:?}");

    // The unit type.
    let nothing: () = ();
    println!("{nothing:?}");
}
