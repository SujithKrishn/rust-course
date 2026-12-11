# Module 08 — Closures and Iterators

> **Goal:** write expressive, functional-style Rust that compiles down to tight loops.
> **Time:** ~4 hours · **Run examples:** `cargo run -p m08_closures_iterators --example iterators`

## 1. Closures

A closure is an anonymous function that can **capture variables from its environment**.

```rust
let add = |a, b| a + b;                       // types inferred
let add_typed = |a: i32, b: i32| -> i32 { a + b };
let threshold = 10;
let is_big = |n: &i32| *n > threshold;        // captures `threshold` by reference
let big: Vec<_> = [5, 12, 30].iter().filter(|n| is_big(n)).collect();
```

Parameter and return types are inferred from the *first use* and then fixed — a closure is
not generic over its arguments.

### How a closure captures

The compiler picks the **least restrictive** mode that the body needs, per variable:

| Body does… | Captures by | Example |
|-----------|-------------|---------|
| only reads | shared reference `&T` | `\|\| println!("{x}")` |
| mutates | mutable reference `&mut T` | `\|\| count += 1` |
| moves/consumes | by value `T` | `\|\| drop(s)` |

Prefix with `move` to force **by-value capture** of everything — essential when the closure must
outlive the current scope (threads, returned closures):

```rust
let name = String::from("ferris");
let greet = move || println!("hi {name}");   // `name` moved into the closure
```

### The `Fn` family

Every closure implements one or more of these traits, determined by what the body does with captures:

| Trait | Can be called | Body… | Typical bound |
|-------|--------------|-------|---------------|
| `FnOnce` | at least once (consumes itself) | may move captured values out | `thread::spawn`, `Option::map` |
| `FnMut` | many times, needs `&mut` | may mutate captures | `Iterator::for_each`, `sort_by_key` |
| `Fn` | many times, shared `&` | only reads captures | callbacks reused concurrently |

`Fn` ⊂ `FnMut` ⊂ `FnOnce`: a `Fn` closure can be used wherever `FnMut` or `FnOnce` is accepted.
**Accept the most permissive bound** you can (`FnOnce` > `FnMut` > `Fn`) so callers have the most freedom.

Plain `fn` items and non-capturing closures coerce to function pointers (`fn(i32) -> i32`).

### Passing and returning closures

```rust
fn apply<F: Fn(i32) -> i32>(f: F, x: i32) -> i32 { f(x) }          // static dispatch, inlinable
fn make_adder(n: i32) -> impl Fn(i32) -> i32 { move |x| x + n }     // one concrete (unnameable) type
fn pick(flag: bool) -> Box<dyn Fn(i32) -> i32> {                    // different closures => dyn
    if flag { Box::new(|x| x + 1) } else { Box::new(|x| x * 2) }
}
let handlers: Vec<Box<dyn Fn(&str)>> = Vec::new();                  // a collection of callbacks
```

## 2. Iterators

An iterator is anything implementing:

```rust
trait Iterator {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;     // everything else is built on this
}
```

### Three ways to iterate a collection

| Call | Yields | Collection afterwards |
|------|--------|----------------------|
| `v.iter()` / `for x in &v` | `&T` | untouched |
| `v.iter_mut()` / `for x in &mut v` | `&mut T` | modified in place |
| `v.into_iter()` / `for x in v` | `T` | consumed |

### Laziness

**Adaptors** (`map`, `filter`, …) build a new iterator and do **no work** until a **consumer**
(`collect`, `sum`, `for`, `count`, …) pulls items through the pipeline.

```rust
let it = (1..).map(|x| x * x).filter(|x| x % 3 == 1);   // nothing has run yet; (1..) is infinite
let firsts: Vec<_> = it.take(4).collect();             // [1, 4, 16, 25]
```

### Adaptor cheat sheet

| Adaptor | Does |
|---------|------|
| `map(f)` | transform each item |
| `filter(p)` / `filter_map(f)` | keep matching / map-and-drop-`None` |
| `enumerate()` | `(index, item)` |
| `zip(other)` | pair up two iterators |
| `chain(other)` | one after the other |
| `take(n)` / `skip(n)` / `step_by(k)` | slice the stream |
| `take_while(p)` / `skip_while(p)` | stop/start at a condition |
| `flat_map(f)` / `flatten()` | map to many, concatenate |
| `rev()` | reverse (needs `DoubleEndedIterator`) |
| `peekable()` | look ahead with `peek()` |
| `scan(init, f)` | stateful map (running totals) |
| `windows(n)` / `chunks(n)` | *slice* methods that yield sub-slices |
| `cloned()` / `copied()` | `&T` → `T` |
| `inspect(f)` | peek at items for debugging |

### Consumer cheat sheet

| Consumer | Returns |
|----------|---------|
| `collect()` | any `FromIterator`: `Vec`, `String`, `HashMap`, `HashSet`, `Result<Vec<_>,_>`, `Option<Vec<_>>`… |
| `sum()` / `product()` | numeric total |
| `count()` / `last()` / `nth(n)` | |
| `min()` / `max()` / `min_by_key(f)` / `max_by(f)` | `Option<Item>` |
| `fold(init, f)` / `reduce(f)` | accumulate |
| `any(p)` / `all(p)` / `find(p)` / `position(p)` | short-circuiting searches |
| `partition(p)` | `(Vec, Vec)` split |
| `unzip()` | `(Vec<A>, Vec<B>)` from pairs |
| `for_each(f)` | side effects |

```rust
let words = ["apple", "bob", "cat"];
let lens: Vec<usize> = words.iter().map(|w| w.len()).collect();
let total: usize = lens.iter().sum();
let longest = words.iter().max_by_key(|w| w.len());
let (short, long): (Vec<_>, Vec<_>) = words.iter().partition(|w| w.len() <= 3);
let sentence = words.iter().map(|w| w.to_uppercase()).collect::<Vec<_>>().join(" ");
let index: std::collections::HashMap<_, _> = words.iter().enumerate().map(|(i, w)| (*w, i)).collect();
```

### Zero-cost abstraction

An iterator chain is typically compiled to the same machine code as a hand-written loop —
often better, because bounds checks are eliminated and the optimiser can vectorise it.
Prefer iterators over index loops for clarity *and* speed.

## 3. Writing your own iterators

```rust
struct Counter { n: u32 }
impl Iterator for Counter {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.n < 5 { self.n += 1; Some(self.n) } else { None }
    }
}
let sum: u32 = Counter { n: 0 }.zip(Counter { n: 0 }.skip(1)).map(|(a, b)| a * b).filter(|x| x % 3 == 0).sum();
```

Implement `IntoIterator` so your type works in `for` loops (typically delegating to an inner collection),
and add `DoubleEndedIterator` / `ExactSizeIterator` where it makes sense.
For quick one-offs, use `std::iter::from_fn`, `successors`, `repeat`, `once`, `empty`.

## 4. Pitfalls

* **Unused laziness:** `v.iter().map(|x| println!("{x}"));` does nothing (and warns). Use `for_each` or a `for` loop.
* **`collect` needs a target type:** annotate the binding or use turbofish `collect::<Vec<_>>()`.
* **Borrowing + closures:** a closure borrowing `v` mutably while you read `v` elsewhere is still a borrow-checker error.
* **`move` ≠ `Copy`:** `move` transfers ownership of non-`Copy` captures; the original is unusable afterwards.
* **Closures aren't `Clone`/`Copy` unless all captures are.**

## Examples

| File | Shows |
|------|-------|
| [`examples/closures.rs`](examples/closures.rs) | capture modes, `Fn`/`FnMut`/`FnOnce`, returning & boxing closures |
| [`examples/iterators.rs`](examples/iterators.rs) | adaptors, consumers, laziness, collecting into different types |
| [`examples/custom_iterator.rs`](examples/custom_iterator.rs) | implementing `Iterator`, `IntoIterator`, `DoubleEndedIterator` |

## Exercises

```bash
cargo test -p m08_closures_iterators
```

1. `apply_twice` — generic over `Fn`
2. `make_adder` — return a capturing closure
3. `make_counter` — return an `FnMut` with private state
4. `compose` — combine two closures
5. `sum_of_squares_of_evens` — filter/map/sum
6. `word_lengths` — map/collect
7. `running_total` — `scan`
8. `top_n` — sort & truncate
9. `dot_product` — `zip`
10. `fib_iter` — an infinite lazy iterator

## Check your understanding

<details><summary>1. When is a closure <code>FnOnce</code> only?</summary>

When its body moves a captured value out (e.g. returns a captured `String` or calls `drop(captured)`), so it can't be called twice.
</details>

<details><summary>2. Why does <code>let v2 = v.iter().map(|x| x * 2);</code> not compute anything?</summary>

Adaptors are lazy. Nothing runs until a consumer such as `collect()` or `sum()` drives the iterator.
</details>

<details><summary>3. Why do you need <code>move</code> when returning a closure that uses a local variable?</summary>

Otherwise the closure would borrow a local that's dropped when the function returns (a dangling reference). `move` captures it by value.
</details>

<details><summary>4. <code>impl Fn(i32) -&gt; i32</code> vs <code>Box&lt;dyn Fn(i32) -&gt; i32&gt;</code> as a return type?</summary>

`impl` = one concrete closure type, static dispatch, no allocation. `Box<dyn …>` = runtime dispatch, needed when different branches return different closures or you store mixed closures.
</details>
