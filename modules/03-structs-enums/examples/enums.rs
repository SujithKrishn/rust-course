//! Data-carrying enums, `Option`, and methods on enums.

#[derive(Debug)]
enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    Color(u8, u8, u8),
}

impl Message {
    fn describe(&self) -> String {
        match self {
            Message::Quit => "quit".to_string(),
            Message::Move { x, y } => format!("move to ({x}, {y})"),
            Message::Write(text) => format!("write {text:?}"),
            Message::Color(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    North,
    East,
    South,
    West,
}

impl Direction {
    fn turn_right(self) -> Self {
        match self {
            Direction::North => Direction::East,
            Direction::East => Direction::South,
            Direction::South => Direction::West,
            Direction::West => Direction::North,
        }
    }
}

// C-like enums can carry explicit discriminants.
#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Level {
    Low = 1,
    Mid = 5,
    High = 10,
}

fn find_user(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("ada"),
        2 => Some("grace"),
        _ => None,
    }
}

fn main() {
    let messages = [
        Message::Quit,
        Message::Move { x: 3, y: -4 },
        Message::Write("hello".to_string()),
        Message::Color(255, 128, 0),
    ];
    for m in &messages {
        println!("{:<28} -> {}", format!("{m:?}"), m.describe());
    }

    let mut d = Direction::North;
    for _ in 0..5 {
        d = d.turn_right();
        print!("{d:?} ");
    }
    println!();

    println!(
        "levels: {} {} {}",
        Level::Low as u8,
        Level::Mid as u8,
        Level::High as u8
    );

    // Option in practice.
    for id in [1, 2, 3] {
        match find_user(id) {
            Some(name) => println!("user {id}: {name}"),
            None => println!("user {id}: not found"),
        }
    }
    let upper = find_user(1).map(|n| n.to_uppercase()).unwrap_or_default();
    let missing = find_user(9).map(|n| n.len()).unwrap_or(0);
    let chained = find_user(2).and_then(|n| n.chars().next());
    println!("{upper} {missing} {chained:?}");
}
