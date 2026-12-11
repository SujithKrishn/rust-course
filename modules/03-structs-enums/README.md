# Module 03 — Structs, Enums and Pattern Matching

> **Goal:** model data precisely with types, then take it apart safely with `match`.
> **Time:** ~3 hours · **Run examples:** `cargo run -p m03_structs_enums --example enums`

## 1. Structs

```rust
#[derive(Debug, Clone, PartialEq)]
struct User {
    name: String,
    email: String,
    age: u32,
    active: bool,
}

let mut u = User { name: "Ada".into(), email: "ada@example.com".into(), age: 36, active: true };
u.age += 1;                                // the *whole* binding must be `mut`
let u2 = User { name: "Bob".into(), ..u }; // struct update syntax (moves non-Copy fields out of `u`)
```

* **Field init shorthand:** `User { name, email, age, active }` when variables share the field names.
* **Tuple structs** give a distinct type to a tuple: `struct Meters(f64);` — the *newtype* pattern.
* **Unit structs** carry no data: `struct Marker;` (useful with traits).
* `#[derive(...)]` auto-implements traits: `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`,
  `PartialOrd`, `Ord`, `Hash`, `Default`.

### Methods and associated functions

```rust
impl Rectangle {
    // Associated function (no self): called as Rectangle::new(..). Often a constructor.
    fn new(width: f64, height: f64) -> Self { Self { width, height } }

    // Methods take self in one of three ways:
    fn area(&self) -> f64 { self.width * self.height }        // read-only borrow
    fn scale(&mut self, k: f64) { self.width *= k; self.height *= k; } // mutable borrow
    fn into_tuple(self) -> (f64, f64) { (self.width, self.height) }    // consumes self
}
```

Rust auto-references on method calls, so `r.area()` works whether `r` is a value or a reference.
You can have multiple `impl` blocks for a type.

## 2. Enums — data that is "one of several things"

Rust enums are **sum types**: each variant may carry different data.

```rust
enum Message {
    Quit,                         // no data
    Move { x: i32, y: i32 },      // named fields
    Write(String),                // tuple-like
    Color(u8, u8, u8),
}
```

This makes illegal states unrepresentable. Instead of a struct with a `kind: u8` and
a pile of mostly-unused optional fields, each variant holds exactly what it needs.

### `Option<T>` — no null

```rust
enum Option<T> { None, Some(T) }
```

There is no null in safe Rust. A value that might be absent has type `Option<T>`
and you *must* handle `None` before you can use the `T`. (Billion-dollar mistake: avoided.)

`Result<T, E>` — covered in module 05 — is the same idea for fallible operations.

## 3. Pattern matching

`match` is an expression and must be **exhaustive**: the compiler checks every case is handled.

```rust
fn describe(m: &Message) -> String {
    match m {
        Message::Quit => "quit".to_string(),
        Message::Move { x, y } => format!("move to ({x}, {y})"),
        Message::Write(text) => format!("write {text:?}"),
        Message::Color(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
    }
}
```

### Pattern toolbox

```rust
match n {
    0 => "zero",
    1 | 2 | 3 => "small",            // alternatives
    4..=9 => "medium",               // inclusive range
    x if x % 2 == 0 => "big even",   // match guard
    _ => "big odd",                  // wildcard / catch-all
}

match point {
    (0, 0) => "origin",
    (x, 0) | (0, x) => "on an axis",     // binding in or-patterns (same name & type in every alt)
    (x, y) if x == y => "diagonal",
    _ => "elsewhere",
}

match msg {
    Message::Move { x: 0, .. } => "vertical",   // `..` ignores the remaining fields
    Message::Color(r @ 200..=255, _, _) => "very red", // `@` binds while testing
    _ => "other",
}
```

Also available: slice patterns (`[first, .., last]`, `[head, rest @ ..]`), references
(`&x`), nested patterns, `ref`/`ref mut`, and **binding modes** that make `match &value` Just Work.

### Shorter forms

```rust
if let Some(x) = maybe { println!("{x}"); }             // one pattern, ignore the rest
if let Some(x) = maybe { .. } else { .. }
let Some(x) = maybe else { return; };                   // let-else: bail out early
while let Some(top) = stack.pop() { .. }                // loop until the pattern fails
let ok = matches!(msg, Message::Move { .. });           // boolean test
```

### Destructuring everywhere

Patterns aren't just for `match`: they work in `let`, function parameters and `for` loops.

```rust
let Point { x, y } = p;
fn print_coords(&(x, y): &(i32, i32)) { .. }
for (i, ch) in text.chars().enumerate() { .. }
```

## 4. Useful `Option` methods

| Method | Meaning |
|--------|---------|
| `unwrap_or(d)` / `unwrap_or_else(f)` / `unwrap_or_default()` | value or fallback |
| `map(f)` | transform the inside, `None` stays `None` |
| `and_then(f)` | chain a function that itself returns an `Option` |
| `filter(p)` | keep `Some` only if the predicate holds |
| `ok_or(e)` | convert into a `Result` |
| `take()` | move the value out, leaving `None` |
| `as_ref()` / `as_mut()` | `&Option<T>` → `Option<&T>` |
| `?` | early return `None` (in a function returning `Option`) |

> Avoid `unwrap()`/`expect()` in library code; they panic. They're fine in tests, examples,
> and when an invariant makes `None` impossible (document it with `expect("why")`).

## Examples

| File | Shows |
|------|-------|
| [`examples/structs.rs`](examples/structs.rs) | all three struct flavours, methods, derive, update syntax |
| [`examples/enums.rs`](examples/enums.rs) | data-carrying variants, `Option`, methods on enums |
| [`examples/patterns.rs`](examples/patterns.rs) | guards, ranges, `@`, slice patterns, `if let`, `let else` |

## Exercises

```bash
cargo test -p m03_structs_enums
```

1. `Rectangle` — constructors, `area`, `can_hold`
2. `Shape` enum — compute areas per variant
3. `Command` stack machine — match + `Option`
4. `classify` — ranges and guards
5. `TrafficLight` — enum state machine
6. `describe_point` — tuple patterns

## Check your understanding

<details><summary>1. What is the difference between <code>self</code>, <code>&amp;self</code> and <code>&amp;mut self</code>?</summary>

`self` consumes the value (caller can't use it afterwards), `&self` borrows read-only, `&mut self` borrows exclusively to mutate.
</details>

<details><summary>2. Why can't you write <code>match x { 1 => .., 2 => .. }</code> for an <code>i32</code>?</summary>

It's not exhaustive: other integers are unhandled. Add `_ => ..`.
</details>

<details><summary>3. How is <code>Option&lt;T&gt;</code> safer than null?</summary>

The type system distinguishes `T` from `Option<T>`; you can't call `T`'s methods on an `Option<T>` without first handling `None`.
</details>

<details><summary>4. When would you pick <code>let else</code> over <code>if let</code>?</summary>

When the happy path should continue in the *same* scope with the extracted binding, and the failure path must diverge (`return`, `continue`, `panic!`).
</details>
