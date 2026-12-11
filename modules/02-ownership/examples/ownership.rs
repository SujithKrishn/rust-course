//! Moves, clones, `Copy` and ownership flowing through functions.

fn takes_ownership(s: String) {
    println!("takes_ownership got: {s}");
} // `s` is dropped here

fn makes_copy(n: i32) {
    println!("makes_copy got: {n}");
}

fn gives_ownership() -> String {
    String::from("a brand new string")
}

fn takes_and_gives_back(s: String) -> String {
    s
}

fn main() {
    // Move: `a` is invalid after this line.
    let a = String::from("hello");
    let b = a;
    println!("b = {b}");
    // println!("{a}"); // <- uncomment to see error[E0382]

    // Clone: explicit deep copy, both stay valid.
    let c = b.clone();
    println!("b = {b}, c = {c}");

    // Copy types are duplicated implicitly.
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
    makes_copy(x);
    println!("x still usable: {x}");

    // Moving into a function.
    let s = String::from("moved into fn");
    takes_ownership(s);
    // println!("{s}"); // <- would not compile

    // Moving out of a function.
    let got = gives_ownership();
    let again = takes_and_gives_back(got);
    println!("round trip: {again}");

    // Partial moves out of a struct/tuple are tracked per field.
    let pair = (String::from("left"), String::from("right"));
    let left = pair.0; // moves only the first field
    println!("{left} / still have {}", pair.1);

    // Drop order: locals are dropped in reverse order of declaration.
    struct Noisy(&'static str);
    impl Drop for Noisy {
        fn drop(&mut self) {
            println!("dropping {}", self.0);
        }
    }
    let _first = Noisy("first");
    let _second = Noisy("second");
    println!("end of main");
}
