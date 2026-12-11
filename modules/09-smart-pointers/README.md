# Module 09 — Smart Pointers

> **Goal:** know when plain references aren't enough, and which pointer type to reach for.
> **Time:** ~4 hours · **Run examples:** `cargo run -p m09_smart_pointers --example rc_refcell`

A **reference** (`&T`) only *borrows*. A **smart pointer** is a struct that acts like a pointer
**and owns** (or co-owns) the data, with extra behaviour — typically via the `Deref` and `Drop` traits.
You've already met two: `String` and `Vec<T>`.

## Picking the right pointer

| Type | Ownership | Mutability | Thread-safe? | Use for |
|------|-----------|------------|--------------|---------|
| `Box<T>` | single owner, heap | normal rules | if `T` is | recursive types, large values, `dyn Trait` |
| `Rc<T>` | **shared** (ref-counted) | none (immutable) | ✗ | many owners in single-threaded code |
| `Arc<T>` | shared (atomic ref-count) | none | ✓ | many owners across threads (Module 11) |
| `Cell<T>` | owned | interior (copy in/out) | ✗ | tiny `Copy` flags/counters |
| `RefCell<T>` | owned | interior, **runtime**-checked borrows | ✗ | mutate through `&` in single thread |
| `Mutex<T>` / `RwLock<T>` | owned | interior, lock-guarded | ✓ | threads (Module 11) |
| `Weak<T>` | non-owning | — | `Rc`/`Arc` variants | back-pointers, caches, break cycles |
| `Cow<'a, T>` | borrowed *or* owned | clone-on-write | if `T` is | avoid allocating unless you must modify |

Common combos: `Rc<RefCell<T>>` (shared + mutable, single thread) and `Arc<Mutex<T>>` (shared + mutable, multi-thread).

## 1. `Box<T>` — heap allocation with one owner

```rust
let b = Box::new(5);           // 5 lives on the heap; `b` is the owner
println!("{}", *b + 1);        // `*` dereferences
```

When do you actually want it?

**a) Recursive types** — the compiler must know a type's size:

```rust
enum List { Cons(i32, List), Nil }          // error[E0072]: recursive type has infinite size
enum List { Cons(i32, Box<List>), Nil }     // OK: a Box is pointer-sized
```

**b) Trait objects** — `Box<dyn Trait>` (Module 06).

**c) Moving big data cheaply** — moving a `Box` copies a pointer, not the payload.

### `Deref` — "acts like a reference"

Implementing `Deref` lets `*x` and method calls reach the inner value, and enables **deref coercion**:
`&Box<String>` → `&String` → `&str` automatically at function-call sites. That's why you can pass
`&my_string` to a `fn(&str)`.

## 2. `Drop` — destructors (RAII)

```rust
impl Drop for Connection {
    fn drop(&mut self) { println!("closing connection"); }
}
```

* Runs automatically when the value goes out of scope; locals drop in **reverse declaration order**,
  struct fields in **declaration order**.
* You cannot call `x.drop()` directly; use `std::mem::drop(x)` to drop early.
* This is how `File`, `MutexGuard`, `Rc`'s count decrement, and `Vec`'s deallocation work —
  **RAII** gives you deterministic cleanup with no `finally`.
* A type cannot be both `Copy` and `Drop`.

## 3. `Rc<T>` — shared ownership (single thread)

```rust
use std::rc::Rc;
let a = Rc::new(String::from("shared"));
let b = Rc::clone(&a);                    // cheap: increments the count (convention: don't write a.clone())
println!("{}", Rc::strong_count(&a));     // 2
```

The value is dropped when the **last** `Rc` goes away. `Rc` gives only *shared* (`&T`) access.
Use it when ownership is genuinely shared — graph nodes, shared config, persistent data structures.

## 4. Interior mutability: `Cell` and `RefCell`

Rust's rule is "no mutation through a shared reference". **Interior mutability** moves that check
from compile time to run time (or uses `Copy` semantics) for the cases the compiler can't prove.

```rust
use std::cell::{Cell, RefCell};

let flag = Cell::new(false);      // get/set by value, no borrows at all
flag.set(true);

let log = RefCell::new(Vec::new());
log.borrow_mut().push("hello");   // `&self`, yet we mutate!
let first = log.borrow()[0];      // Ref<Vec<..>> guard; released at end of statement
```

`RefCell` enforces the same aliasing rules as references, **at runtime**:
many `borrow()`s *or* one `borrow_mut()`, otherwise it **panics**
(`already borrowed: BorrowMutError`). Use `try_borrow`/`try_borrow_mut` if you'd rather get a `Result`.

> Interior mutability is an escape hatch, not a default. Reach for ordinary `&mut` first.

### `Rc<RefCell<T>>`

```rust
let shared = Rc::new(RefCell::new(0));
let a = Rc::clone(&shared);
*a.borrow_mut() += 1;
*shared.borrow_mut() += 10;
assert_eq!(*shared.borrow(), 11);       // both handles see the same value
```

## 5. Reference cycles and `Weak<T>`

`Rc` counts only **strong** references. A cycle (A → B → A) never reaches 0 → **memory leak**
(safe, but a leak). Break cycles with `Weak<T>`, a non-owning pointer that doesn't keep the value alive:

```rust
let strong = Rc::new(5);
let weak: Weak<i32> = Rc::downgrade(&strong);
assert_eq!(*weak.upgrade().unwrap(), 5);   // upgrade() -> Option<Rc<T>>: Some while a strong ref exists
drop(strong);
assert!(weak.upgrade().is_none());      // the value is gone
```

Classic use — a tree where children own their children (`Rc`) but point **up** to the parent with `Weak`.

## 6. `Cow<'a, B>` — clone on write

```rust
use std::borrow::Cow;
fn normalise(input: &str) -> Cow<'_, str> {
    if input.contains(' ') { Cow::Owned(input.replace(' ', "_")) }   // allocate only when needed
    else { Cow::Borrowed(input) }
}
```

## 7. Cheat sheet — "which one?"

* Need heap data with one owner → `Box`.
* Need several owners, one thread → `Rc`; several threads → `Arc`.
* Need to mutate through `&` → `Cell` (Copy) / `RefCell` (anything); across threads → `Mutex`/`RwLock`/atomics.
* Parent pointers / caches / observers → `Weak`.
* "Maybe borrowed, maybe owned" → `Cow`.

## Examples

| File | Shows |
|------|-------|
| [`examples/boxes.rs`](examples/boxes.rs) | `Box`, recursive enum, `Deref` on your own type, deref coercion |
| [`examples/rc_refcell.rs`](examples/rc_refcell.rs) | `Rc`, `RefCell`, `Cell`, `Weak`, the runtime borrow panic |
| [`examples/drop.rs`](examples/drop.rs) | drop order, early `drop`, RAII guards, `Cow` |

## Exercises

```bash
cargo test -p m09_smart_pointers
```

1. `List` — a cons list built from `Box`
2. `Bst` — a binary search tree with `Option<Box<Node>>`
3. `make_shared` / `bump_all` / `clone_handles` — `Rc<RefCell<i32>>`
4. `Guard` — implement `Drop` to log cleanup order
5. `TreeNode` — parent/child with `Rc` and `Weak`

## Check your understanding

<details><summary>1. Why does a recursive enum need <code>Box</code>?</summary>

Without indirection its size would be infinite. A `Box` is a fixed-size pointer to heap data, so the enum has a known size.
</details>

<details><summary>2. What happens on <code>let a = c.borrow_mut(); let b = c.borrow_mut();</code> with a <code>RefCell</code>?</summary>

The second call panics at runtime (`already borrowed`). The compiler can't catch it — that is the trade-off for interior mutability.
</details>

<details><summary>3. How can <code>Rc</code> leak memory in safe Rust?</summary>

Two values holding strong `Rc`s to each other never reach count 0. Use `Weak` for one direction.
</details>

<details><summary>4. Why can't you call <code>value.drop()</code> yourself?</summary>

It would drop twice (once manually, once at scope end). Use `std::mem::drop(value)`, which *moves* the value in and lets it drop immediately.
</details>
