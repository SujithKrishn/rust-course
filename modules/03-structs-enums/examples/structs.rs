//! Struct flavours, methods, `derive`, update syntax and the newtype pattern.

#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    email: String,
    age: u32,
    active: bool,
}

impl User {
    fn new(name: &str, email: &str, age: u32) -> Self {
        Self {
            name: name.to_string(),
            email: email.to_string(),
            age,
            active: true,
        }
    }

    fn birthday(&mut self) {
        self.age += 1;
    }

    fn summary(&self) -> String {
        format!("{} <{}> ({})", self.name, self.email, self.age)
    }

    fn deactivate(self) -> Self {
        Self { active: false, ..self }
    }
}

// Tuple struct = newtype: distinct types stop you mixing up units.
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Feet(f64);

impl From<Feet> for Meters {
    fn from(f: Feet) -> Self {
        Meters(f.0 * 0.3048)
    }
}

// Unit struct.
#[derive(Debug, Default)]
struct Marker;

#[derive(Debug, Default)]
#[allow(dead_code)] // fields are only read through the derived Debug
struct Settings {
    verbose: bool,
    retries: u8,
    name: String,
}

fn main() {
    let mut ada = User::new("Ada", "ada@example.com", 36);
    ada.birthday();
    println!("{}", ada.summary());
    println!("{ada:#?}");

    // Struct update syntax: take the rest from another value.
    let bob = User {
        name: "Bob".to_string(),
        email: "bob@example.com".to_string(),
        ..ada.clone()
    };
    println!("{}", bob.summary());
    println!("equal? {}", ada == bob);

    let retired = ada.deactivate();
    println!("active after deactivate: {}", retired.active);

    // Newtypes.
    let height: Meters = Feet(6.0).into();
    println!("{height:?}");

    // Default + partial override.
    let s = Settings {
        retries: 3,
        ..Default::default()
    };
    println!("{s:?} {:?}", Marker);
}
