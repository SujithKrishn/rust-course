//! Strings are UTF-8: lengths, slicing, building, searching and parsing.

fn main() {
    // Bytes vs chars.
    let hindi = "नमस्ते";
    println!("{hindi}: {} bytes, {} chars", hindi.len(), hindi.chars().count());
    println!("chars: {:?}", hindi.chars().collect::<Vec<_>>());
    println!("first 3 bytes: {}", &hindi[0..3]);

    let accented = "héllo";
    for (i, c) in accented.char_indices() {
        print!("{i}:{c} ");
    }
    println!();

    // Building strings.
    let mut s = String::with_capacity(16);
    s.push_str("hello");
    s.push(',');
    s += " world";
    let shouted = s.to_uppercase();
    println!("{s} / {shouted}");

    let a = String::from("left");
    let b = String::from("right");
    let joined = a + "-" + &b; // `a` is moved, `b` is only borrowed
    println!("{joined} (b still usable: {b})");
    let formatted = format!("{joined}/{b}/{}", 3 + 4);
    println!("{formatted}");

    // Searching and splitting.
    let line = "  name = Ferris the Crab  ";
    let line = line.trim();
    if let Some((key, value)) = line.split_once('=') {
        println!("key={:?} value={:?}", key.trim(), value.trim());
    }
    println!("{:?}", "a,b,,c".split(',').collect::<Vec<_>>());
    println!("{:?}", "one two   three".split_whitespace().collect::<Vec<_>>());
    println!("{:?}", "l1\nl2\r\nl3".lines().collect::<Vec<_>>());
    println!(
        "find 'r': {:?}, contains 'Crab': {}",
        line.find('r'),
        line.contains("Crab")
    );
    println!("replace: {}", "a-b-c".replace('-', "+"));

    // Parsing.
    println!(
        "{:?} {:?} {:?}",
        "42".parse::<i32>(),
        "x".parse::<i32>().is_err(),
        "3.5".parse::<f64>()
    );

    // Reversing by chars (not bytes!) and checking a palindrome.
    let reversed: String = "stressed".chars().rev().collect();
    println!("{reversed}");
    let is_pal = |t: &str| {
        let cleaned: Vec<char> = t
            .chars()
            .filter(|c| c.is_alphanumeric())
            .flat_map(char::to_lowercase)
            .collect();
        cleaned.iter().eq(cleaned.iter().rev())
    };
    println!("palindrome? {}", is_pal("A man, a plan, a canal: Panama"));

    // &str <-> String
    let owned: String = "literal".to_string();
    let borrowed: &str = &owned;
    let owned_again: String = borrowed.to_owned();
    println!("{owned} {borrowed} {owned_again}");
}
