# Module 06 — Generics and Traits

> **Goal:** write reusable code that is still zero-cost, and learn Rust's answer to interfaces/inheritance.
> **Time:** ~4 hours · **Run examples:** `cargo run -p m06_generics_traits --example traits`

## 1. Generics

Generics let one definition work for many types.

```rust
fn largest<T: PartialOrd + Copy>(items: &[T]) -> T { /* ... */ }

struct Point<T> { x: T, y: T }
struct Pair<A, B> { first: A, second: B }

impl<T> Point<T> {                     // methods for every T
    fn x(&self) -> &T { &self.x }
}
impl Point<f64> {                      // methods only when T = f64
    fn distance_from_origin(&self) -> f64 { (self.x.powi(2) + self.y.powi(2)).sqrt() }
}
```

`Option<T>`, `Result<T, E>`, `Vec<T>` and `HashMap<K, V>` are all ordinary generic types.

### Zero-cost: monomorphization

The compiler generates a specialised copy of a generic function for each concrete type
it is used with (`largest::<i32>`, `largest::<f64>`...). There is **no runtime dispatch and no boxing**,
so generics are as fast as hand-written code — at the price of slightly bigger binaries and compile times.

### Const generics

Parameterise by values, e.g. array length: `fn sum<const N: usize>(a: [i32; N]) -> i32`.

## 2. Traits — shared behaviour

A **trait** is a collection of methods a type can promise to provide. Think "interface",
but richer (default methods, associated types/consts, blanket impls) and open to extension.

```rust
trait Summary {
    fn author(&self) -> String;                       // required
    fn summarize(&self) -> String {                   // default (overridable)
        format!("(Read more from {}...)", self.author())
    }
}

struct Tweet { user: String, text: String }
impl Summary for Tweet {
    fn author(&self) -> String { format!("@{}", self.user) }
}
```

### The orphan rule

You may implement a trait for a type only if **the trait or the type is local to your crate**.
(So you can't `impl Display for Vec<T>`; wrap it in a newtype instead.) This guarantees that two
crates can never provide conflicting impls.

### Trait bounds

```rust
fn notify<T: Summary>(item: &T) { ... }                    // generic + bound
fn notify2(item: &impl Summary) { ... }                    // sugar for the same thing
fn both<T>(x: &T) -> String where T: Summary + std::fmt::Debug { ... }  // `where` for readability
fn make() -> impl Summary { Tweet { .. } }                 // return *some* type that implements it
```

Conditional methods and **blanket impls**:

```rust
impl<T: Display> Pair<T> { fn show(&self) { ... } }        // only when T: Display
impl<T: Display> MyToString for T { ... }                  // implement for *every* Display type
```

### Associated types and constants

```rust
trait Iterator {
    type Item;                                   // associated type: the implementor chooses ONE
    fn next(&mut self) -> Option<Self::Item>;
}
trait Shape { const SIDES: u32; }
```

Use an associated type when there's exactly one sensible choice per implementor (`Iterator::Item`);
use a generic parameter (`trait From<T>`) when a type can implement the trait many times.

### Supertraits

```rust
trait Pet: Display + Clone { fn name(&self) -> String; }   // implementors must also be Display + Clone
```

## 3. Standard traits you will use daily

| Trait | Purpose | `derive`? |
|-------|---------|-----------|
| `Debug` / `Display` | `{:?}` developer output / `{}` user output | Debug only |
| `Clone` / `Copy` | explicit / implicit duplication | ✓ |
| `PartialEq` / `Eq` | `==` (Eq: reflexive; floats are PartialEq only) | ✓ |
| `PartialOrd` / `Ord` | `<`, `>`, `sort()` | ✓ |
| `Hash` | usable as a `HashMap` key | ✓ |
| `Default` | `T::default()` | ✓ |
| `From<T>` / `Into<T>` | infallible conversion (implement `From`, get `Into` free) | |
| `TryFrom<T>` | fallible conversion | |
| `AsRef<T>` | cheap reference-to-reference conversion | |
| `Iterator` / `IntoIterator` | `for` loops and adaptors | |
| `Deref` / `Drop` | smart pointers / destructors | |
| `Add`, `Sub`, `Mul`, `Index`, `Neg`… (`std::ops`) | operator overloading | |
| `Send` / `Sync` | thread-safety markers (auto traits) | |

**Operator overloading** is just trait implementation:

```rust
impl Add for Point<i32> {
    type Output = Point<i32>;
    fn add(self, rhs: Self) -> Self::Output { Point { x: self.x + rhs.x, y: self.y + rhs.y } }
}
```

## 4. Trait objects — dynamic dispatch

When the concrete type isn't known until runtime (a heterogeneous list, plugins, callbacks),
use `dyn Trait` behind a pointer:

```rust
let animals: Vec<Box<dyn Animal>> = vec![Box::new(Dog), Box::new(Cat)];
for a in &animals { println!("{}", a.speak()); }   // resolved through a vtable at runtime
```

A `&dyn Trait` / `Box<dyn Trait>` is a **fat pointer**: data pointer + vtable pointer.

### Static vs dynamic dispatch

| | Generics / `impl Trait` | `dyn Trait` |
|---|---|---|
| Dispatch | compile time (monomorphised, inlinable) | runtime (vtable call) |
| Collections of mixed types | ✗ (one concrete `T`) | ✓ |
| Binary size | grows with each instantiation | one copy |
| Speed | fastest | small indirection cost |
| Default choice | ✓ | when you need heterogeneity/erasure |

### Object safety (dyn compatibility)

A trait is usable as `dyn Trait` only if its methods can go in a vtable: no generic methods
(without `where Self: Sized`), no `Self` in return position (e.g. `Clone::clone` isn't), and no `const`s
needing `Self` (roughly). If you hit "the trait cannot be made into an object", that's the cause.

## 5. Rust has no inheritance — composition instead

Share behaviour with: traits + default methods, generics, **composition** (a struct holding another),
and `Deref` only for genuine smart pointers (don't abuse it as inheritance).

## Examples

| File | Shows |
|------|-------|
| [`examples/generics.rs`](examples/generics.rs) | generic fns/structs, bounds, `where`, const generics, monomorphization |
| [`examples/traits.rs`](examples/traits.rs) | defining/implementing traits, defaults, `impl Trait`, operators, blanket impl |
| [`examples/trait_objects.rs`](examples/trait_objects.rs) | `Box<dyn Trait>`, dispatch comparison, supertraits |

## Exercises

```bash
cargo test -p m06_generics_traits
```

1. `largest` — generic with bounds
2. `Animal` trait — default method + override + `dyn` collection
3. `Point<T>` — operator overloading with generic bounds
4. `Stack<T>` — a generic container
5. `Shape` trait objects — `total_area`
6. `Countdown` — implement `Iterator`
7. `join_display` — `T: Display` bound

## Check your understanding

<details><summary>1. Why are generics "zero-cost"?</summary>

Each use is monomorphised into concrete code at compile time, so calls are static and can be inlined; there's no boxing or runtime type check.
</details>

<details><summary>2. Why can't you <code>impl Display for Vec&lt;i32&gt;</code> in your crate?</summary>

Orphan rule: both the trait and the type are foreign. Wrap it: <code>struct Wrapper(Vec&lt;i32&gt;);</code> then implement `Display` for `Wrapper`.
</details>

<details><summary>3. When must you use <code>Box&lt;dyn Trait&gt;</code> instead of <code>impl Trait</code>?</summary>

When one value (or collection) must hold different concrete types, or a function returns different types in different branches.
</details>

<details><summary>4. What is the difference between an associated type and a generic parameter on a trait?</summary>

An associated type is fixed per implementing type (one `Iterator::Item` per iterator); a generic parameter lets one type implement the trait several times (`From<i32>`, `From<&str>`).
</details>
