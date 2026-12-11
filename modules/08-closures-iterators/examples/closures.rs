//! Closure capture modes, the Fn traits, returning and boxing closures.

fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 {
    f(x)
}

fn call_mut<F: FnMut()>(mut f: F, times: usize) {
    for _ in 0..times {
        f();
    }
}

fn call_once<F: FnOnce() -> String>(f: F) -> String {
    f() // consumes f
}

fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

fn make_accumulator() -> impl FnMut(i32) -> i32 {
    let mut total = 0;
    move |x| {
        total += x;
        total
    }
}

fn choose(op: &str) -> Box<dyn Fn(i32, i32) -> i32> {
    match op {
        "add" => Box::new(|a, b| a + b),
        "mul" => Box::new(|a, b| a * b),
        _ => Box::new(|_, _| 0),
    }
}

/// A named alias keeps complex boxed-closure types readable.
type Callback = Box<dyn Fn(&str) -> String>;

fn double(x: i32) -> i32 {
    x * 2
}

fn main() {
    // 1. Captures by shared reference.
    let factor = 3;
    let times_factor = |x| x * factor;
    println!("{} {}", apply(times_factor, 5), factor); // `factor` still usable

    // 2. Captures by mutable reference.
    let mut hits = 0;
    call_mut(|| hits += 1, 4);
    println!("hits = {hits}");

    // 3. Captures by move (FnOnce): the String is consumed.
    let owned = String::from("moved into the closure");
    println!("{}", call_once(move || owned));
    // println!("{owned}"); // <- error: value moved

    // 4. Returning closures.
    let add10 = make_adder(10);
    println!("{} {}", add10(1), add10(2));
    let mut acc = make_accumulator();
    println!("{} {} {}", acc(5), acc(5), acc(5));

    // 5. Box<dyn Fn> when the concrete closure type varies.
    for op in ["add", "mul", "nope"] {
        println!("{op}: {}", choose(op)(6, 7));
    }

    // 6. Functions coerce to the same bounds as closures.
    println!("{} {}", apply(double, 21), apply(i32::abs, -4));

    // 7. A vector of callbacks.
    let mut callbacks: Vec<Callback> = Vec::new();
    callbacks.push(Box::new(|s| s.to_uppercase()));
    callbacks.push(Box::new(|s| s.chars().rev().collect()));
    callbacks.push(Box::new(move |s| format!("{s}{factor}")));
    for cb in &callbacks {
        println!("{}", cb("rust"));
    }

    // 8. Sorting with a closure key / comparator.
    let mut people = vec![("Ada", 36), ("Grace", 45), ("Linus", 28)];
    people.sort_by_key(|&(_, age)| std::cmp::Reverse(age));
    println!("{people:?}");
}
