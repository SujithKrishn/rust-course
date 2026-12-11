use m06_generics_traits::exercises::*;
use std::f64::consts::PI;

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn largest_for_many_types() {
    assert_eq!(largest(&[3, 9, 2]), Some(9));
    assert_eq!(largest(&[-1.5, -0.5, -2.0]), Some(-0.5));
    assert_eq!(largest(&['x', 'b', 'z', 'a']), Some('z'));
    assert_eq!(largest::<u8>(&[]), None);
    assert_eq!(largest(&["pear", "apple"]), Some("pear"));
}

#[test]
fn animals_use_default_and_override() {
    let rex = Dog { name: "Rex".into() };
    let tom = Cat { name: "Tom".into() };
    assert_eq!(rex.name(), "Rex");
    assert_eq!(rex.sound(), "Woof");
    assert_eq!(rex.speak(), "Rex says Woof");
    assert_eq!(tom.sound(), "Meow");
    assert_eq!(tom.speak(), "Tom ignores you");
}

#[test]
fn chorus_of_trait_objects() {
    let animals: Vec<Box<dyn Animal>> = vec![
        Box::new(Dog { name: "Rex".into() }),
        Box::new(Cat { name: "Tom".into() }),
        Box::new(Dog { name: "Fido".into() }),
    ];
    assert_eq!(
        chorus(&animals),
        vec!["Rex says Woof", "Tom ignores you", "Fido says Woof"]
    );
    assert!(chorus(&[]).is_empty());
}

#[test]
fn generic_point_addition() {
    let a = Point { x: 1, y: 2 } + Point { x: 10, y: 20 };
    assert_eq!(a, Point { x: 11, y: 22 });
    let b = Point { x: 0.5, y: 1.5 } + Point { x: 0.25, y: 0.25 };
    assert_eq!(b, Point { x: 0.75, y: 1.75 });
    assert!(close(Point { x: 3.0, y: 4.0 }.distance_from_origin(), 5.0));
}

#[test]
fn generic_stack() {
    let mut s: Stack<String> = Stack::new();
    assert!(s.is_empty());
    assert_eq!(s.peek(), None);
    assert_eq!(s.pop(), None);
    s.push("a".to_string());
    s.push("b".to_string());
    assert_eq!(s.len(), 2);
    assert_eq!(s.peek().map(String::as_str), Some("b"));
    assert_eq!(s.pop(), Some("b".to_string()));
    assert_eq!(s.pop(), Some("a".to_string()));
    assert!(s.is_empty());

    let mut ints = Stack::new();
    ints.push(1);
    assert_eq!(ints.pop(), Some(1));
}

#[test]
fn shapes_as_trait_objects() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle(1.0)),
        Box::new(Square(2.0)),
        Box::new(Triangle { base: 3.0, height: 4.0 }),
    ];
    assert!(close(total_area(&shapes), PI + 4.0 + 6.0));
    let names: Vec<_> = shapes.iter().map(|s| s.name()).collect();
    assert_eq!(names, vec!["circle", "square", "shape"]);
    assert!(close(total_area(&[]), 0.0));
}

#[test]
fn countdown_iterator() {
    assert_eq!(Countdown(3).collect::<Vec<_>>(), vec![3, 2, 1]);
    assert_eq!(Countdown(0).count(), 0);
    // Iterator adaptors come for free.
    assert_eq!(Countdown(5).filter(|n| n % 2 == 1).sum::<u32>(), 9);
    assert_eq!(Countdown(4).map(|n| n * n).collect::<Vec<_>>(), vec![16, 9, 4, 1]);
}

#[test]
fn joins_displayable_things() {
    assert_eq!(join_display(&[1, 2, 3]), "1, 2, 3");
    assert_eq!(join_display(&["a", "b"]), "a, b");
    assert_eq!(join_display(&[1.5]), "1.5");
    assert_eq!(join_display::<i32>(&[]), "");
}
