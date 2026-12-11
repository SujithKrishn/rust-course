//! Declarative macros: fragments, repetition, recursion, DSL arms, hygiene, code generation.

use std::collections::BTreeMap;

// 1. Fragments are parsed as whole syntax nodes, so precedence is preserved.
macro_rules! square {
    ($x:expr) => {
        $x * $x
    };
}

// 2. Multiple rules + repetition with an optional trailing comma.
macro_rules! my_vec {
    () => { Vec::new() };
    ($x:expr; $n:expr) => { vec![$x; $n] };
    ($($x:expr),+ $(,)?) => {{
        let mut v = Vec::new();
        $( v.push($x); )+
        v
    }};
}

// 3. Key => value syntax (a tiny DSL).
macro_rules! btree {
    ($($k:expr => $v:expr),* $(,)?) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k, $v); )*
        m
    }};
}

// 4. Recursion: count the arguments.
macro_rules! count {
    () => { 0usize };
    ($head:expr $(, $tail:expr)* $(,)?) => { 1usize + count!($($tail),*) };
}

// 5. Keyword-ish arms.
macro_rules! calc {
    ($a:expr, plus, $b:expr) => {
        $a + $b
    };
    ($a:expr, times, $b:expr) => {
        $a * $b
    };
    ($a:expr, minus, $b:expr) => {
        $a - $b
    };
}

// 6. `stringify!` shows the source tokens: a self-describing assertion.
macro_rules! check {
    ($cond:expr) => {
        if $cond {
            println!("  ok:     {}", stringify!($cond));
        } else {
            println!("  FAILED: {}", stringify!($cond));
        }
    };
}

// 7. Generate items (a struct and an impl) from a compact description.
macro_rules! make_struct {
    ($name:ident { $($field:ident : $ty:ty),* $(,)? }) => {
        #[derive(Debug, Default)]
        #[allow(dead_code)] // fields are only read through the derived Debug
        struct $name {
            $($field: $ty),*
        }
        impl $name {
            fn field_names() -> &'static [&'static str] {
                &[$(stringify!($field)),*]
            }
        }
    };
}

// 8. A string-backed enum: one source of truth for variants and their text.
macro_rules! string_enum {
    ($name:ident { $($variant:ident => $text:expr),+ $(,)? }) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        enum $name { $($variant),+ }

        impl $name {
            fn as_str(&self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }
            fn all() -> &'static [$name] {
                &[$($name::$variant),+]
            }
        }
    };
}

// 9. Hygiene: the macro's `x` and the caller's `x` are different variables.
macro_rules! double_it {
    ($e:expr) => {{
        let x = 2; // invisible to the caller's `$e`
        $e * x
    }};
}

make_struct!(Config {
    host: String,
    port: u16,
    verbose: bool
});
string_enum!(Color { Red => "red", Green => "green", Blue => "blue" });

fn main() {
    println!("square!(3 + 1) = {}", square!(3 + 1));

    let a: Vec<i32> = my_vec![];
    let b = my_vec![1, 2, 3,];
    let c = my_vec!["x"; 3];
    println!("{a:?} {b:?} {c:?}");

    let m = btree! { "one" => 1, "two" => 2, "three" => 3 };
    println!("{m:?}");

    println!("count = {}", count!(10, 20, 30, 40));
    println!(
        "calc = {} {} {}",
        calc!(2, plus, 3),
        calc!(4, times, 5),
        calc!(9, minus, 4)
    );

    println!("checks:");
    let (x, y) = (3, 4);
    check!(x * x + y * y == 25);
    check!(x > y);

    let cfg = Config {
        host: "localhost".into(),
        port: 8080,
        verbose: true,
    };
    println!(
        "{cfg:?} fields={:?} default={:?}",
        Config::field_names(),
        Config::default()
    );

    for color in Color::all() {
        print!("{color:?}={} ", color.as_str());
    }
    println!();

    let x = 100; // the caller's own `x`
    println!("hygiene: {}", double_it!(x + 1)); // (100 + 1) * 2, NOT (2 + 1) * 2
}
