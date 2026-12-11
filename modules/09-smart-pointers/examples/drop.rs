//! `Drop`, destruction order, RAII guards and `Cow`.

use std::borrow::Cow;
use std::cell::RefCell;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  drop({})", self.0);
    }
}

struct Pair {
    _first: Noisy,
    _second: Noisy,
}

/// An RAII guard: does its cleanup when it goes out of scope, even on early return or panic.
struct Timer<'a> {
    label: &'a str,
    log: &'a RefCell<Vec<String>>,
}

impl<'a> Timer<'a> {
    fn start(label: &'a str, log: &'a RefCell<Vec<String>>) -> Self {
        log.borrow_mut().push(format!("start {label}"));
        Timer { label, log }
    }
}

impl Drop for Timer<'_> {
    fn drop(&mut self) {
        self.log.borrow_mut().push(format!("stop {}", self.label));
    }
}

fn work(log: &RefCell<Vec<String>>, bail_early: bool) {
    let _t = Timer::start("work", log);
    if bail_early {
        return; // the guard is still dropped
    }
    log.borrow_mut().push("did the work".into());
}

fn normalise(input: &str) -> Cow<'_, str> {
    if input.contains(' ') {
        Cow::Owned(input.replace(' ', "_"))
    } else {
        Cow::Borrowed(input)
    }
}

fn main() {
    println!("locals drop in reverse order:");
    {
        let _a = Noisy("a");
        let _b = Noisy("b");
        let _c = Noisy("c");
    }

    println!("struct fields drop in declaration order:");
    {
        let _p = Pair {
            _first: Noisy("first"),
            _second: Noisy("second"),
        };
    }

    println!("early drop with mem::drop:");
    let early = Noisy("early");
    drop(early);
    println!("  (still in main)");

    println!("moved values drop once, at the new owner:");
    {
        let x = Noisy("moved");
        let _y = x; // x is moved, not dropped here
        println!("  moved into _y");
    }

    println!("`let _ = ...` drops immediately; `let _x = ...` waits for scope end:");
    {
        let _ = Noisy("underscore");
        let _named = Noisy("named");
        println!("  end of block");
    }

    println!("RAII guard:");
    let log = RefCell::new(Vec::new());
    work(&log, false);
    work(&log, true);
    println!("  {:?}", log.borrow());

    println!("Cow:");
    for s in ["no_spaces", "has some spaces"] {
        let out = normalise(s);
        let kind = match &out {
            Cow::Borrowed(_) => "borrowed (no allocation)",
            Cow::Owned(_) => "owned (allocated)",
        };
        println!("  {out} -> {kind}");
    }
    println!("end of main");
}
