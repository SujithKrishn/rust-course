//! Module 06 exercises. Replace every `todo!()` and make `cargo test -p m06_generics_traits` pass.
#![allow(unused_variables, unused_imports, dead_code)]

use std::fmt::Display;
use std::ops::Add;

// ----------------------------------------------------------- 1. Generic fn

/// The largest element, or `None` for an empty slice.
/// Needs `PartialOrd` to compare and `Copy` to return by value.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    todo!()
}

// ------------------------------------------- 2. Trait with a default method

pub trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;

    /// Default behaviour: `"{name} says {sound}"`, e.g. `"Rex says Woof"`.
    fn speak(&self) -> String {
        todo!()
    }
}

pub struct Dog {
    pub name: String,
}

pub struct Cat {
    pub name: String,
}

/// `name` is the dog's name, `sound` is `"Woof"`. Keep the default `speak`.
impl Animal for Dog {
    fn name(&self) -> String {
        todo!()
    }
    fn sound(&self) -> String {
        todo!()
    }
}

/// `name` is the cat's name, `sound` is `"Meow"`.
/// Override `speak` to return `"{name} ignores you"`.
impl Animal for Cat {
    fn name(&self) -> String {
        todo!()
    }
    fn sound(&self) -> String {
        todo!()
    }
    // TODO: override `speak`
}

/// What every animal says, in order. Takes trait objects.
pub fn chorus(animals: &[Box<dyn Animal>]) -> Vec<String> {
    todo!()
}

// --------------------------------------------- 3. Generic struct + operators

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point<T> {
    pub x: T,
    pub y: T,
}

/// Add two points component-wise. Works for any `T` that can be added to itself.
impl<T: Add<Output = T>> Add for Point<T> {
    type Output = Point<T>;
    fn add(self, rhs: Self) -> Self::Output {
        todo!()
    }
}

impl Point<f64> {
    /// Straight-line distance to `(0, 0)`.
    pub fn distance_from_origin(&self) -> f64 {
        todo!()
    }
}

// --------------------------------------------------- 4. Generic container

/// A last-in-first-out stack.
#[derive(Debug)]
pub struct Stack<T> {
    items: Vec<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        todo!()
    }
    pub fn push(&mut self, item: T) {
        todo!()
    }
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }
    /// Look at the top element without removing it.
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }
    pub fn len(&self) -> usize {
        todo!()
    }
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

// ---------------------------------------------------------- 5. Trait objects

pub trait Shape {
    fn area(&self) -> f64;

    /// Default name; implementors may override it.
    fn name(&self) -> &'static str {
        "shape"
    }
}

/// A circle with the given radius. Name: `"circle"`.
pub struct Circle(pub f64);
/// A square with the given side. Name: `"square"`.
pub struct Square(pub f64);
/// A triangle with the given base and height. Keep the *default* name.
pub struct Triangle {
    pub base: f64,
    pub height: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        todo!()
    }
    // TODO: override `name`
}

impl Shape for Square {
    fn area(&self) -> f64 {
        todo!()
    }
    // TODO: override `name`
}

impl Shape for Triangle {
    fn area(&self) -> f64 {
        todo!()
    }
}

/// Sum of the areas of a mixed collection of shapes.
pub fn total_area(shapes: &[Box<dyn Shape>]) -> f64 {
    todo!()
}

// ------------------------------------------------------- 6. Implement Iterator

/// Counts down from `n` to `1`, then stops: `Countdown(3)` yields `3, 2, 1`.
pub struct Countdown(pub u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        todo!()
    }
}

// ------------------------------------------------------ 7. Trait bound: Display

/// Join the `Display` form of every item with `", "`. Empty slice -> `""`.
pub fn join_display<T: Display>(items: &[T]) -> String {
    todo!()
}
