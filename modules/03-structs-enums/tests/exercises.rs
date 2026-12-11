use m03_structs_enums::exercises::*;
use std::f64::consts::PI;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn rectangle_basics() {
    let r = Rectangle::new(3.0, 4.0);
    assert_eq!(
        r,
        Rectangle {
            width: 3.0,
            height: 4.0
        }
    );
    assert!(close(r.area(), 12.0));
    assert_eq!(Rectangle::square(5.0), Rectangle::new(5.0, 5.0));
    assert!(close(Rectangle::square(5.0).area(), 25.0));
}

#[test]
fn rectangle_can_hold() {
    let big = Rectangle::new(10.0, 8.0);
    let small = Rectangle::new(3.0, 2.0);
    let wide = Rectangle::new(11.0, 1.0);
    assert!(big.can_hold(&small));
    assert!(!small.can_hold(&big));
    assert!(!big.can_hold(&wide));
    assert!(!big.can_hold(&big)); // strictly smaller
}

#[test]
fn shape_areas_and_names() {
    let c = Shape::Circle { radius: 2.0 };
    let r = Shape::Rect {
        width: 3.0,
        height: 4.5,
    };
    let t = Shape::Triangle { base: 6.0, height: 5.0 };
    assert!(close(c.area(), PI * 4.0));
    assert!(close(r.area(), 13.5));
    assert!(close(t.area(), 15.0));
    assert_eq!(c.name(), "circle");
    assert_eq!(r.name(), "rectangle");
    assert_eq!(t.name(), "triangle");
}

#[test]
fn stack_machine_happy_path() {
    use Command::*;
    assert_eq!(run(&[]), Some(vec![]));
    assert_eq!(run(&[Push(1), Push(2), Push(3)]), Some(vec![1, 2, 3]));
    assert_eq!(run(&[Push(2), Push(3), Add]), Some(vec![5]));
    assert_eq!(run(&[Push(2), Push(3), Mul, Dup, Add]), Some(vec![12]));
    assert_eq!(run(&[Push(1), Push(2), Pop]), Some(vec![1]));
}

#[test]
fn stack_machine_underflow() {
    use Command::*;
    assert_eq!(run(&[Pop]), None);
    assert_eq!(run(&[Push(1), Add]), None);
    assert_eq!(run(&[Mul]), None);
    assert_eq!(run(&[Dup]), None);
    assert_eq!(run(&[Push(1), Pop, Pop]), None);
}

#[test]
fn classify_ranges() {
    assert_eq!(classify(-100), "negative");
    assert_eq!(classify(-1), "negative");
    assert_eq!(classify(0), "zero");
    assert_eq!(classify(1), "small");
    assert_eq!(classify(9), "small");
    assert_eq!(classify(10), "medium");
    assert_eq!(classify(99), "medium");
    assert_eq!(classify(100), "large");
    assert_eq!(classify(i32::MAX), "large");
}

#[test]
fn traffic_light_cycle() {
    use TrafficLight::*;
    assert_eq!(Red.next(), Green);
    assert_eq!(Green.next(), Yellow);
    assert_eq!(Yellow.next(), Red);
    assert_eq!(Red.duration_secs(), 30);
    assert_eq!(Green.duration_secs(), 25);
    assert_eq!(Yellow.duration_secs(), 5);
    let full_cycle: u32 = [Red, Green, Yellow].iter().map(|l| l.duration_secs()).sum();
    assert_eq!(full_cycle, 60);
}

#[test]
fn point_descriptions() {
    assert_eq!(describe_point((0, 0)), "origin");
    assert_eq!(describe_point((5, 0)), "x-axis");
    assert_eq!(describe_point((-5, 0)), "x-axis");
    assert_eq!(describe_point((0, 3)), "y-axis");
    assert_eq!(describe_point((0, -3)), "y-axis");
    assert_eq!(describe_point((1, 1)), "quadrant 1");
    assert_eq!(describe_point((-1, 1)), "quadrant 2");
    assert_eq!(describe_point((-1, -1)), "quadrant 3");
    assert_eq!(describe_point((1, -1)), "quadrant 4");
}
