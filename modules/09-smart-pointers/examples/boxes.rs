//! `Box<T>`, recursive types, `Deref` and deref coercion.

use std::ops::{Deref, DerefMut};

// A recursive type needs indirection.
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use List::{Cons, Nil};

impl List {
    fn sum(&self) -> i32 {
        match self {
            Cons(v, rest) => v + rest.sum(),
            Nil => 0,
        }
    }
}

// Our own smart pointer: a tuple struct that derefs to what it holds.
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

impl<T> DerefMut for MyBox<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}

fn greet(name: &str) {
    println!("Hello, {name}!");
}

trait Speak {
    fn speak(&self) -> String;
}
struct Dog;
struct Robot(u32);
impl Speak for Dog {
    fn speak(&self) -> String {
        "woof".into()
    }
}
impl Speak for Robot {
    fn speak(&self) -> String {
        format!("beep #{}", self.0)
    }
}

fn main() {
    // The simplest Box.
    let b = Box::new(5);
    println!("{} {}", *b + 1, b);

    // Cons list: 1 -> 2 -> 3 -> Nil
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
    println!("{list:?} sum={}", list.sum());

    // Deref lets us use `*` and method calls on our wrapper.
    let mut x = MyBox::new(String::from("Rust"));
    x.push_str("acean"); // DerefMut -> String::push_str
    println!("{} (len {})", *x, x.len());

    // Deref coercion: &MyBox<String> -> &String -> &str.
    greet(&x);
    greet(&Box::new(String::from("boxed")));

    // Moving a Box moves a pointer, not the (potentially huge) payload.
    let big = Box::new([0u8; 1_000_000]);
    let moved = big;
    println!("array of {} bytes lives on the heap", moved.len());

    // Box<dyn Trait>: heterogeneous values behind one type.
    let things: Vec<Box<dyn Speak>> = vec![Box::new(Dog), Box::new(Robot(7))];
    for t in &things {
        println!("{}", t.speak());
    }

    // Unboxing moves the value back to the stack.
    let boxed = Box::new(String::from("unbox me"));
    let plain: String = *boxed;
    println!("{plain}");
}
