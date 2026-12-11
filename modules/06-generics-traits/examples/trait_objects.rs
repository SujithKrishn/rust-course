//! Dynamic dispatch with `dyn Trait`, compared with static dispatch.

use std::fmt::Display;

trait Shape {
    fn area(&self) -> f64;
    fn name(&self) -> String;
}

struct Circle(f64);
struct Rect(f64, f64);

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.0 * self.0
    }
    fn name(&self) -> String {
        "circle".into()
    }
}

impl Shape for Rect {
    fn area(&self) -> f64 {
        self.0 * self.1
    }
    fn name(&self) -> String {
        "rect".into()
    }
}

// Static dispatch: one monomorphised copy per T, no vtable.
fn print_static<T: Shape>(s: &T) {
    println!("static : {} {:.2}", s.name(), s.area());
}

// Dynamic dispatch: one copy, call goes through a vtable.
fn print_dynamic(s: &dyn Shape) {
    println!("dynamic: {} {:.2}", s.name(), s.area());
}

// A heterogeneous collection is only possible with trait objects.
fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    shapes.iter().map(|s| s.area()).sum()
}

// Returning different concrete types from different branches needs Box<dyn ...>.
fn pick(kind: &str) -> Box<dyn Shape> {
    match kind {
        "circle" => Box::new(Circle(1.0)),
        _ => Box::new(Rect(2.0, 3.0)),
    }
}

// Supertraits: anything Labelled must also be Display.
trait Labelled: Display {
    fn label(&self) -> String {
        format!("[{}]", self)
    }
}

impl Labelled for i32 {}
impl Labelled for String {}

fn main() {
    print_static(&Circle(2.0));
    print_dynamic(&Rect(2.0, 5.0));

    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle(1.0)),
        Box::new(Rect(3.0, 4.0)),
        pick("circle"),
        pick("other"),
    ];
    for s in &shapes {
        println!("{:>6}: {:.3}", s.name(), s.area());
    }
    println!("total area = {:.3}", total_area(&shapes));

    println!("{} {}", 7.label(), String::from("hi").label());

    // A trait object is a fat pointer: data pointer + vtable pointer.
    println!("size_of::<&Circle>() = {}", size_of::<&Circle>());
    println!("size_of::<&dyn Shape>() = {}", size_of::<&dyn Shape>());
}
