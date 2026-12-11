# Rust Cheat Sheet

A one-page reminder. Each section points at the module that teaches it properly.

## Bindings & types (01)

```rust
let x = 5;                 // immutable
let mut y = 5;             // mutable
let x = x + 1;             // shadowing
const MAX: u32 = 100;      // compile-time constant
let t: (i32, &str) = (1, "a");   let (a, b) = t;   t.0
let arr: [i32; 3] = [1, 2, 3];   let zeros = [0u8; 8];
let n = 300_i32 as u8;     // `as` truncates;  u8::try_from(300) -> Err
```

| Integers | `i8 i16 i32 i64 i128 isize` · `u8 u16 u32 u64 u128 usize` |
|---|---|
| Floats | `f32 f64` |
| Other | `bool` · `char` (4 bytes, Unicode scalar) · `()` unit · `!` never |

## Functions & control flow (01)

```rust
fn add(a: i32, b: i32) -> i32 { a + b }          // last expression, no `;`, is the return value
if c { .. } else if d { .. } else { .. }          // an expression: let v = if c { 1 } else { 2 };
loop { break value; }   while cond { }   for i in 0..n { }   for x in &v { }
'outer: for .. { for .. { break 'outer; } }
```

## Ownership & borrowing (02)

```rust
let s2 = s1;               // move (String is not Copy)       let s3 = s2.clone();   // explicit copy
fn read(s: &String) {}     // shared borrow  (many allowed)
fn edit(s: &mut String) {} // exclusive borrow (one at a time, no shared at the same time)
let part: &str = &s[0..3]; let sl: &[i32] = &v[1..];       // slices
```
Rules: one owner · values drop when the owner leaves scope · `&T` xor `&mut T` · references never outlive data.

## Structs, enums, patterns (03)

```rust
#[derive(Debug, Clone, PartialEq)]
struct P { x: i32, y: i32 }
impl P { fn new(x: i32, y: i32) -> Self { Self { x, y } }  fn norm(&self) -> i32 { .. }  fn bump(&mut self) {} }
enum E { A, B(i32), C { name: String } }

match e { E::A => .., E::B(n) if n > 0 => .., E::B(_) => .., E::C { name } => .., }
if let Some(x) = opt { }   let Some(x) = opt else { return };   while let Some(t) = stack.pop() { }
matches!(e, E::A | E::B(_))
```

## Collections (04)

```rust
let mut v = vec![1, 2, 3];  v.push(4); v.pop(); v.len(); v[0]; v.get(9); v.iter().sum::<i32>(); v.sort(); v.dedup();
let mut s = String::new();  s.push_str("hi"); s += "!"; format!("{s}-{}", 1); s.chars().count(); s.len(); &s[..2];
use std::collections::{HashMap, HashSet, BTreeMap, VecDeque, BinaryHeap};
let mut m = HashMap::new(); m.insert("k", 1); *m.entry("k").or_insert(0) += 1; m.get("k"); m.contains_key("k");
```

## Errors (05)

```rust
fn f() -> Result<T, E> { let v = g()?; Ok(v) }       // `?` returns early on Err/None
opt.unwrap_or(0)  opt.map(f)  opt.and_then(g)  opt.ok_or("msg")  res.map_err(MyErr::from)  res.ok()
fn main() -> Result<(), Box<dyn std::error::Error>> { .. }
// custom error: enum + impl Display + impl Error + impl From<Source>
```

## Generics & traits (06)

```rust
fn largest<T: PartialOrd + Copy>(xs: &[T]) -> T where T: Debug { .. }
trait Shape { fn area(&self) -> f64; fn name(&self) -> String { "shape".into() } }
impl Shape for Circle { .. }
fn show(x: &impl Display) {}   fn make() -> impl Iterator<Item = u32> { .. }
let shapes: Vec<Box<dyn Shape>> = vec![Box::new(c), Box::new(r)];     // dynamic dispatch
impl<T: Add<Output = T>> Add for Point<T> { type Output = Point<T>; fn add(self, o: Self) -> Self { .. } }
```
Derive: `Debug Clone Copy PartialEq Eq PartialOrd Ord Hash Default`.

## Lifetimes (07)

```rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str { .. }
struct View<'a> { text: &'a str }
impl<'a> View<'a> { fn text(&self) -> &'a str { self.text } }
// elision: 1 input ref -> output; &self -> output.      'static = lives for the whole program
```

## Closures & iterators (08)

```rust
let add = |a, b| a + b;      let own = move || println!("{s}");
fn call<F: Fn(i32) -> i32>(f: F);    // Fn: shared · FnMut: mutates captures · FnOnce: consumes captures
fn adder(n: i32) -> impl Fn(i32) -> i32 { move |x| x + n }

v.iter().filter(|x| ..).map(|x| ..).enumerate().zip(w.iter()).take(5).skip(1).rev().chain(..)
 .collect::<Vec<_>>()  .sum::<i32>()  .count()  .fold(0, |a, x| a + x)  .any(..)  .all(..)  .find(..)  .max_by_key(..)
```

## Smart pointers (09)

| Type | Use |
|------|-----|
| `Box<T>` | heap value, recursive types, `dyn Trait` |
| `Rc<T>` / `Arc<T>` | shared ownership (single-thread / multi-thread) |
| `RefCell<T>` / `Cell<T>` | interior mutability (runtime-checked / Copy) |
| `Weak<T>` | non-owning link, breaks cycles |
| `Cow<'a, T>` | borrowed-or-owned |
| `Rc<RefCell<T>>` · `Arc<Mutex<T>>` | shared **and** mutable |

## Modules & testing (10)

```rust
mod a { pub mod b { pub fn f() {} } }   use a::b::f;   pub use ..;   super::   crate::
#[cfg(test)] mod tests { use super::*; #[test] fn it_works() { assert_eq!(1 + 1, 2); } }
// cargo test | cargo test name | cargo test -- --nocapture | doc tests: ``` blocks in /// comments
```

## Concurrency (11)

```rust
let h = thread::spawn(move || work());   h.join().unwrap();
thread::scope(|s| { s.spawn(|| use_borrowed(&data)); });
let (tx, rx) = mpsc::channel();   tx.send(1)?;   for m in rx { }
let c = Arc::new(Mutex::new(0));   *c.lock().unwrap() += 1;
AtomicUsize::new(0).fetch_add(1, Ordering::Relaxed);
```

## Async (12)

```rust
#[tokio::main] async fn main() { let (a, b) = tokio::join!(f(), g()); }
let h = tokio::spawn(async move { .. });   h.await?;
tokio::select! { v = f() => .., _ = sleep(d) => .. }       tokio::time::timeout(d, fut).await
```

## Macros & unsafe (13)

```rust
macro_rules! sq { ($x:expr) => { $x * $x }; }       // $(..),* repetition, $crate, #[macro_export]
unsafe { *raw_ptr += 1; }                            // 5 powers: raw deref · unsafe fn · static mut · unsafe trait · union
```

## Everyday commands

```bash
cargo new app | cargo run | cargo check | cargo build --release | cargo test | cargo fmt | cargo clippy
cargo add crate | cargo doc --open | cargo tree | cargo update | rustup update | rustc --explain E0382
```
