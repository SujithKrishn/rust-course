# Module 02 — Ownership, Borrowing and Slices

> **Goal:** internalise the idea that makes Rust *Rust*: memory safety without a garbage collector.
> **Time:** ~3–4 hours · **Run examples:** `cargo run -p m02_ownership --example ownership`

This is the hardest module for newcomers. Go slowly, read the compiler errors —
they are unusually good — and re-run the examples while editing them to *break* the rules on purpose.

## 1. Stack, heap and why ownership exists

* The **stack** stores fixed-size values (`i32`, `bool`, `[u8; 4]`, pointers) and is
  popped automatically when a function returns.
* The **heap** stores values whose size is only known at runtime or that must outlive
  a frame (`String`, `Vec<T>`, `Box<T>`). Someone has to free that memory — exactly once.

Languages solve "who frees it?" with a garbage collector (Java, Go) or manual
discipline (C/C++). Rust solves it at compile time with **ownership**.

## 2. The three rules

1. Every value has exactly one **owner**.
2. There can only be one owner at a time.
3. When the owner goes out of scope, the value is **dropped** (memory freed, destructors run).

```rust
{
    let s = String::from("hello"); // s owns the heap buffer
}                                  // s goes out of scope -> `drop` frees the buffer
```

## 3. Moves

Assigning or passing a heap-owning value **moves** ownership. The old binding is dead:

```rust
let a = String::from("hi");
let b = a;              // ownership moves a -> b
// println!("{a}");     // error[E0382]: borrow of moved value: `a`
```

A move copies only the small stack part (pointer, length, capacity); the heap buffer
is *not* copied, and `a` is invalidated so there is never a double free.

Passing to a function moves too:

```rust
fn consume(s: String) { /* s dropped at the end */ }
let s = String::from("x");
consume(s);
// s is gone here
```

### Clone and Copy

* `.clone()` makes an explicit deep copy. It's visible in the code, so you can see the cost.
* Types that are `Copy` (all integers, floats, `bool`, `char`, tuples/arrays of `Copy`
  types, shared references `&T`) are duplicated bit-for-bit on assignment — no move.
  A type can be `Copy` only if it has no destructor (`Drop`) and owns no heap data.

## 4. Borrowing with references

Moving everything in and out of functions is tedious. Instead, **borrow**:

```rust
fn len(s: &String) -> usize { s.len() }   // &T: shared (read-only) borrow
fn add(s: &mut String) { s.push('!'); }   // &mut T: exclusive (read-write) borrow

let mut s = String::from("hi");
let n = len(&s);
add(&mut s);
```

### The borrowing rules (the borrow checker enforces these)

At any given time you may have **either**:

* any number of shared references `&T`, **or**
* exactly one mutable reference `&mut T`,

and references must always be **valid** (never outlive the data).

This is "aliasing XOR mutability". It statically rules out data races, iterator
invalidation, and use-after-free:

```rust
let mut v = vec![1, 2, 3];
let first = &v[0];     // shared borrow
v.push(4);             // error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
println!("{first}");
```

### Non-lexical lifetimes (NLL)

A borrow lasts until its **last use**, not to the end of the block, so this compiles:

```rust
let mut s = String::from("a");
let r1 = &s;
println!("{r1}");      // last use of r1
let r2 = &mut s;       // fine: r1 is no longer live
r2.push('b');
```

### Dangling references are impossible

```rust
fn dangle() -> &String {          // error[E0106]: missing lifetime specifier
    let s = String::from("x");
    &s                            // s is dropped here; the reference would dangle
}
```

The fix is to return the `String` itself (transfer ownership). Lifetimes get their own
module (07).

## 5. Slices

A slice is a **borrowed view** into a contiguous sequence: a pointer plus a length.

```rust
let s = String::from("hello world");
let hello: &str = &s[0..5];      // string slice
let v = [1, 2, 3, 4, 5];
let mid: &[i32] = &v[1..4];      // [2, 3, 4]
```

* `&str` is a slice of UTF-8 bytes. String-slice indices are **byte** offsets and must
  fall on character boundaries or the program panics.
* String literals have type `&'static str`.
* **API tip:** accept `&str` rather than `&String`, and `&[T]` rather than `&Vec<T>`.
  They accept strictly more callers (deref coercion turns `&String` into `&str`).

Because slices borrow, the compiler stops you from invalidating them:

```rust
let mut s = String::from("hello world");
let w = first_word(&s);   // borrows s
s.clear();                // error[E0502]: needs &mut while `w` is still alive
println!("{w}");
```

## 6. Cheat sheet

| I want to…                        | Use                    |
|-----------------------------------|------------------------|
| read a value without taking it    | `&T`                   |
| modify a value in place           | `&mut T`               |
| take ownership (consume)          | `T`                    |
| keep using the original afterwards| `.clone()` (or borrow) |
| accept any string-like input      | `&str`                 |
| accept any contiguous sequence    | `&[T]`                 |

## Examples

| File | Shows |
|------|-------|
| [`examples/ownership.rs`](examples/ownership.rs) | moves, clone, Copy, ownership through functions |
| [`examples/borrowing.rs`](examples/borrowing.rs) | `&`, `&mut`, NLL, the aliasing rules |
| [`examples/slices.rs`](examples/slices.rs) | string and array slices, `first_word` |

## Exercises

```bash
cargo test -p m02_ownership
```

1. `longest_word_len` — borrow a `&str`
2. `first_word` — return a slice of the input
3. `append_exclaim` — mutate through `&mut String`
4. `take_and_return_len` — take ownership, give it back
5. `swap_ends` — mutate a slice in place
6. `max_window_sum` — work with slices and `windows`

## Check your understanding

<details><summary>1. Why can't you use a <code>String</code> after passing it by value to a function?</summary>

Ownership moved into the function; its parameter was dropped when the function returned. Rust forbids the stale binding at compile time.
</details>

<details><summary>2. Why is <code>let r; { let x = 5; r = &x; } println!("{r}");</code> rejected?</summary>

`x` is dropped at the end of the inner block, so `r` would dangle. The borrow checker sees that the reference outlives the data.
</details>

<details><summary>3. Why does <code>i32</code> not move but <code>String</code> does?</summary>

`i32` implements `Copy` (cheap bitwise copy, no heap, no destructor). `String` owns a heap allocation, so duplicating it silently would be expensive and risk a double free.
</details>

<details><summary>4. Can you hold <code>&mut x</code> and <code>&x</code> at the same time?</summary>

Not while both are live. Mutable access must be exclusive.
</details>

<details><summary>5. Why prefer <code>fn f(s: &amp;str)</code> over <code>fn f(s: &amp;String)</code>?</summary>

`&str` accepts string literals, `&String` (via deref coercion) and slices of either; `&String` only accepts the latter.
</details>
