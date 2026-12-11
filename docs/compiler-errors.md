# The 12 compiler errors every Rust beginner meets

Each one is the borrow checker or type system *protecting you*. For every code, run `rustc --explain EXXXX` for the full story.

---

## E0382 — use of moved value

```rust
let a = String::from("hi");
let b = a;
println!("{a}");        // error[E0382]: borrow of moved value: `a`
```
**Why:** `String` owns heap memory; assignment moved ownership to `b`. **Fix:** borrow (`&a`), clone (`a.clone()`), or restructure so you don't need `a` again.
*(Module 02)*

## E0499 — two mutable borrows

```rust
let mut s = String::new();
let r1 = &mut s;
let r2 = &mut s;        // error[E0499]: cannot borrow `s` as mutable more than once at a time
r1.push('a'); r2.push('b');
```
**Why:** `&mut` is exclusive. **Fix:** finish using `r1` before creating `r2` (NLL ends a borrow at its last use), or split the data (`split_at_mut`).

## E0502 — mutable borrow while a shared borrow is alive

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];
v.push(4);              // error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
println!("{first}");
```
**Why:** `push` may reallocate and invalidate `first`. **Fix:** copy the value out (`let first = v[0];`), or use `first` before mutating.

## E0505 — move out while borrowed

```rust
let s = String::from("x");
let r = &s;
drop(s);                // error[E0505]: cannot move out of `s` because it is borrowed
println!("{r}");
```
**Fix:** don't move/drop while a reference is still needed.

## E0506 — assign to a borrowed value

```rust
let mut x = 5;
let r = &x;
x = 6;                  // error[E0506]: cannot assign to `x` because it is borrowed
println!("{r}");
```

## E0384 — assigning twice to an immutable variable

```rust
let x = 5;
x = 6;                  // error[E0384]
```
**Fix:** `let mut x`, or shadow with a new `let x`. *(Module 01)*

## E0308 — mismatched types

```rust
fn f() -> i32 { "five" }            // expected `i32`, found `&str`
let n: u32 = -1;                    // E0600/E0308 family: negative literal into unsigned
fn g() -> i32 { 5; }                // a trailing `;` turns the value into `()`
```
**Fix:** convert explicitly (`as`, `.into()`, `parse()`), and watch stray semicolons.

## E0277 — trait bound not satisfied

```rust
fn show<T: std::fmt::Display>(t: T) { println!("{t}") }
show(vec![1]);          // error[E0277]: `Vec<i32>` doesn't implement `std::fmt::Display`
let x: f64 = 1.0; let y: i32 = 2;  x + y;   // cannot add `i32` to `f64`
```
**Fix:** use `{:?}` for `Debug`, implement the trait, `derive` it, or convert types. Also the home of "`Rc<..>` cannot be sent between threads safely". *(Module 06, 11)*

## E0599 — no method found

```rust
let x = 5;
x.push(1);              // error[E0599]: no method named `push` found for type `{integer}`
struct P; P.area();     // method not defined — or the trait providing it isn't imported (`use std::io::Write;`)
```
**Fix:** check the type, and look for a missing `use TraitName;`.

## E0106 — missing lifetime specifier

```rust
fn longest(a: &str, b: &str) -> &str { a }   // error[E0106]
```
**Why:** with two input references the compiler can't tell which one the output borrows. **Fix:** `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`. *(Module 07)*

## E0597 / E0515 — does not live long enough / returns a reference to a local

```rust
let r;
{ let x = 5; r = &x; }  // error[E0597]: `x` does not live long enough
fn f() -> &'static str { let s = String::from("a"); &s }   // error[E0515]: cannot return reference to local variable
```
**Fix:** return an owned value (`String`), or make the owner live longer.

## E0373 — closure may outlive the current function

```rust
fn spawn_it() { let v = vec![1]; std::thread::spawn(|| println!("{v:?}")); }  // error[E0373]
```
**Fix:** `move ||` to give the closure ownership. *(Module 08, 11)*

---

## Warnings worth taking seriously

| Warning | Meaning |
|---------|---------|
| `unused_must_use` | you ignored a `Result`/iterator/future that does nothing unless used |
| `unused_variables` | prefix with `_` if intentional |
| `clippy::needless_range_loop` | use an iterator instead of `for i in 0..v.len()` |
| `clippy::clone_on_copy` | you cloned a `Copy` type |
| `dead_code` | an item is never used |

## A debugging routine that works

1. Read the **first** error only; the rest may be knock-on effects.
2. Read the labels: where was the value *created*, *moved/borrowed*, and *used again*?
3. Read the `help:` line — it is right surprisingly often.
4. Shrink the problem: comment things out until the error is ~5 lines.
5. `rustc --explain EXXXX`, then ask the community ([users.rust-lang.org](https://users.rust-lang.org), the Rust Discord) with the minimal example.
