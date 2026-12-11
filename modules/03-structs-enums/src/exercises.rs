//! Module 03 exercises. Replace every `todo!()` and make `cargo test -p m03_structs_enums` pass.
#![allow(unused_variables, unused_imports)]

use std::f64::consts::PI;

// ---------------------------------------------------------------- 1. Structs

#[derive(Debug, Clone, PartialEq)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

impl Rectangle {
    /// Build a rectangle from a width and height.
    pub fn new(width: f64, height: f64) -> Self {
        todo!()
    }

    /// Build a square with the given side length.
    pub fn square(size: f64) -> Self {
        todo!()
    }

    pub fn area(&self) -> f64 {
        todo!()
    }

    /// `true` if `other` fits strictly inside `self` (both dimensions smaller).
    pub fn can_hold(&self, other: &Rectangle) -> bool {
        todo!()
    }
}

// ----------------------------------------------------------------- 2. Enums

#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rect { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

impl Shape {
    /// Area of the shape. Circle: `PI * r^2`. Triangle: `base * height / 2`.
    pub fn area(&self) -> f64 {
        todo!()
    }

    /// `"circle"`, `"rectangle"` or `"triangle"`.
    pub fn name(&self) -> &'static str {
        todo!()
    }
}

// ------------------------------------------------------ 3. Match + Option

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Command {
    Push(i32),
    Pop,
    Add,
    Mul,
    Dup,
}

/// Run a tiny stack machine and return the final stack (bottom first).
///
/// * `Push(n)` pushes `n`.
/// * `Pop` discards the top.
/// * `Add` / `Mul` pop two values and push their sum / product.
/// * `Dup` pushes a copy of the top.
///
/// If any command needs more values than the stack holds, return `None`.
pub fn run(commands: &[Command]) -> Option<Vec<i32>> {
    todo!()
}

// ----------------------------------------------------- 4. Ranges and guards

/// * `n < 0`        -> `"negative"`
/// * `n == 0`       -> `"zero"`
/// * `1..=9`        -> `"small"`
/// * `10..=99`      -> `"medium"`
/// * everything else -> `"large"`
pub fn classify(n: i32) -> &'static str {
    todo!()
}

// ------------------------------------------------------- 5. State machine

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrafficLight {
    Red,
    Green,
    Yellow,
}

impl TrafficLight {
    /// Red -> Green -> Yellow -> Red -> ...
    pub fn next(self) -> TrafficLight {
        todo!()
    }

    /// Red = 30, Green = 25, Yellow = 5.
    pub fn duration_secs(self) -> u32 {
        todo!()
    }
}

// ------------------------------------------------------ 6. Tuple patterns

/// Describe where a point is, using exactly these strings:
/// `"origin"`, `"x-axis"`, `"y-axis"`, `"quadrant 1"` .. `"quadrant 4"`.
/// Quadrants are numbered counter-clockwise starting at (+, +).
pub fn describe_point(p: (i32, i32)) -> &'static str {
    todo!()
}
