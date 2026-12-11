# Module 01 — Rust Basics

> **Goal:** be fluent in Rust's everyday syntax: bindings, types, functions and control flow.
> **Time:** ~2–3 hours · **Run examples:** `cargo run -p m01_basics --example variables`

## 1. Variables and mutability

Bindings are **immutable by default**. Opt in to mutation with `mut`:

```rust
let x = 5;
// x = 6;          // error[E0384]: cannot assign twice to immutable variable
let mut y = 5;
y += 1;            // fine
```

Why? Immutability makes code easier to reason about, and it lets the compiler
prove things (especially around concurrency — see Module 11).

### Shadowing

You can re-declare a name with `let`. This is *not* mutation: it creates a new
binding, and may even change the type.

```rust
let spaces = "   ";
let spaces = spaces.len();   // &str -> usize, perfectly legal
```

### Constants and statics

```rust
const SECONDS_PER_DAY: u32 = 60 * 60 * 24; // type annotation required, evaluated at compile time
static GREETING: &str = "hello";           // a single memory location for the whole program
```

Use `const` by default; `static` when you need a fixed address (or `static mut`,
which is `unsafe` — avoid it).

## 2. Scalar types

| Kind      | Types                                                  |
|-----------|--------------------------------------------------------|
| Signed    | `i8 i16 i32 i64 i128 isize`                            |
| Unsigned  | `u8 u16 u32 u64 u128 usize`                            |
| Float     | `f32 f64` (default `f64`)                              |
| Boolean   | `bool`                                                 |
| Character | `char` — 4 bytes, a Unicode scalar value (`'a'`, `'🦀'`) |

* The default integer type is `i32`. `usize`/`isize` match the pointer width and
  are what you use for indexing and lengths.
* Literals: `1_000_000`, `0xff`, `0o77`, `0b1010`, `b'A'` (a `u8`), `2.5e3`.
* **No implicit numeric conversions.** Use `as`, `From`/`Into`, or `TryFrom`:

```rust
let a: i32 = 300;
let b = a as u8;                 // 44 — silently truncates! `as` never fails
let c = u8::try_from(a);         // Err(TryFromIntError) — prefer this when it matters
let d: i64 = i64::from(a);       // lossless widening via From
```

### Integer overflow

* **Debug builds** panic on overflow. **Release builds** wrap (two's complement).
* Make your intent explicit with the family of methods:
  `checked_add` (→ `Option`), `wrapping_add`, `saturating_add`, `overflowing_add`.

## 3. Compound types

```rust
let tup: (i32, f64, char) = (500, 6.4, 'z');
let (x, y, z) = tup;          // destructuring
let first = tup.0;            // index with a dot

let arr = [1, 2, 3, 4, 5];    // fixed length, stack allocated: [i32; 5]
let zeros = [0u8; 16];        // sixteen zeros
let third = arr[2];           // bounds-checked at runtime -> panic if out of range
```

The unit type `()` is an empty tuple — the "no meaningful value" type that
functions return by default.

## 4. Functions

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b            // no semicolon: this is the return value (an *expression*)
}
```

* Parameter and return types are always annotated; local types are inferred.
* **Statements** perform an action and return nothing (`let x = 1;`).
  **Expressions** evaluate to a value (`1 + 2`, a block `{ ... }`, `if`, `match`).
  Adding a `;` turns an expression into a statement — a classic beginner bug is
  `a + b;` returning `()` instead of the sum.
* Use `return` for early exits.

## 5. Control flow

### `if` is an expression

```rust
let label = if n % 2 == 0 { "even" } else { "odd" };   // both arms must have the same type
```

Conditions must be `bool` — there is no "truthy" integer.

### Loops

```rust
loop { break; }                       // infinite until `break`; `break value` returns a value
while cond { ... }
for i in 0..5 { }                     // 0,1,2,3,4   (exclusive)
for i in 0..=5 { }                    // 0..5 inclusive
for item in &collection { }           // borrow each element
for (i, item) in v.iter().enumerate() { }
for i in (0..10).rev().step_by(2) { } // 9,7,5,3,1
```

Prefer `for` over index-based `while`: it is shorter, can't go out of bounds,
and is just as fast.

Labelled loops let you break out of nested ones:

```rust
'outer: for a in 1..10 {
    for b in 1..10 {
        if a * b > 20 { break 'outer; }
    }
}
```

## 6. Printing

```rust
println!("{} + {} = {}", 1, 2, 1 + 2);
println!("{name} is {age}");        // inline captured identifiers
println!("{:?}", vec![1, 2]);       // Debug
println!("{:#?}", some_struct);     // pretty Debug
println!("{:>8.2}", 3.14159);       // width 8, 2 decimals, right aligned
println!("{:08b}", 5u8);            // 00000101
```

## Examples

| File | Shows |
|------|-------|
| [`examples/variables.rs`](examples/variables.rs) | mutability, shadowing, constants |
| [`examples/types.rs`](examples/types.rs) | numeric types, casts, overflow helpers, tuples, arrays |
| [`examples/control_flow.rs`](examples/control_flow.rs) | `if`, loops, labels, ranges |

## Exercises

Open [`src/exercises.rs`](src/exercises.rs), replace each `todo!()`, and run:

```bash
cargo test -p m01_basics
```

1. `fahrenheit_to_celsius`
2. `fizzbuzz`
3. `fibonacci`
4. `is_prime`
5. `collatz_steps`
6. `sum_of_digits`

## Check your understanding

<details><summary>1. Why does <code>let x = 5; x = 6;</code> fail but <code>let x = 5; let x = 6;</code> succeed?</summary>

The first tries to *mutate* an immutable binding. The second *shadows*: it creates a brand-new binding named `x`.
</details>

<details><summary>2. What does <code>fn f() -> i32 { 5; }</code> do?</summary>

It fails to compile: the trailing `;` makes the block evaluate to `()`, not `i32`.
</details>

<details><summary>3. What is the difference between <code>200u8 as i8</code> and <code>i8::try_from(200u8)</code>?</summary>

`as` reinterprets/truncates silently and yields `-56`; `try_from` returns `Err` because 200 does not fit in an `i8`.
</details>

<details><summary>4. Does <code>for i in 0..n</code> include <code>n</code>?</summary>

No. `0..n` is exclusive; use `0..=n` to include `n`.
</details>
