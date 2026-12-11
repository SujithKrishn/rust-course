# Module 13 — Macros and Unsafe Rust

> **Goal:** write declarative macros, and understand exactly what `unsafe` does (and doesn't) mean.
> **Time:** ~4 hours · **Run examples:** `cargo run -p m13_macros_unsafe --example macros`

---

# Part A — Macros

Functions work on *values*; **macros work on code**. A macro takes tokens, and expands them into more code
**at compile time**, before type checking. You've been using them all along: `println!`, `vec!`, `assert_eq!`, `matches!`.

Why macros exist: variadic arguments (`println!("{} {}", a, b)`), compile-time code generation, small DSLs,
removing boilerplate that traits/generics can't express.

## 1. Declarative macros: `macro_rules!`

A macro is a list of **rules**: `(pattern) => { expansion };`. The first rule whose pattern matches wins.

```rust
macro_rules! square {
    ($x:expr) => { $x * $x };
}
assert_eq!(square!(3 + 1), 16);      // $x is matched as ONE expression node => (3+1)*(3+1), unlike C's #define
```

### Fragment specifiers (what `$name:kind` matches)

| Kind | Matches | Example |
|------|---------|---------|
| `expr` | an expression | `1 + 2`, `foo(x)` |
| `ident` | an identifier | `my_var`, `Point` |
| `ty` | a type | `Vec<u8>`, `&str` |
| `pat` | a pattern | `Some(x)`, `1..=5` |
| `literal` | a literal | `42`, `"hi"` |
| `stmt` / `block` / `item` | a statement / `{ ... }` / an item (fn, struct…) | |
| `path` / `vis` / `lifetime` / `meta` | `std::fmt::Debug` / `pub` / `'a` / attribute contents | |
| `tt` | a single **token tree** — the universal wildcard | `foo`, `(a, b)`, `{ ... }` |

### Repetition

`$( ... ) sep rep` where `rep` is `*` (0+), `+` (1+) or `?` (0/1), and `sep` is an optional separator token:

```rust
macro_rules! my_vec {
    () => { Vec::new() };
    ($($x:expr),+ $(,)?) => {{            // `$(,)?` allows a trailing comma
        let mut v = Vec::new();
        $( v.push($x); )+                 // repeat once per matched $x
        v
    }};
}
let v = my_vec![1, 2, 3,];
```

The expansion repeats `$( ... )+` once per element captured by the *same-depth* repetition in the pattern.

### Useful tricks

* **Recursion:** a rule can invoke the macro on the tail (`count!($($rest),*)`) — see exercise `count!`/`max_of!`.
  There is a recursion limit (`#![recursion_limit = "256"]`).
* **`$crate`:** in exported macros, refer to your own crate as `$crate::path` so it works from other crates.
* **`#[macro_export]`:** puts the macro at the crate root, usable by dependants (`use mycrate::my_vec;`).
* **`stringify!($e)`** turns tokens into a string — great for assertions and logging.
* **Hygiene:** variables defined *inside* a macro don't clash with the caller's names (and vice versa).
  Pass an `ident` in if the macro must define a name the caller can use.
* **Debugging:** `cargo expand` (install `cargo-expand`) shows the expansion; `trace_macros!` on nightly.

### When *not* to use a macro

If a generic function or trait does the job, prefer it: functions give better error messages, IDE support and
type checking. Reach for macros when you need variable arity, new syntax, or to generate items.

## 2. Procedural macros (overview)

Written as ordinary Rust functions that take a `TokenStream` and return one, living in a special crate with
`proc-macro = true`. Three flavours:

| Kind | Looks like | Examples |
|------|------------|----------|
| **Derive** | `#[derive(Serialize)]` | `serde`, `thiserror`, `clap::Parser` |
| **Attribute** | `#[tokio::main]`, `#[route(GET, "/")]` | `tokio`, web frameworks |
| **Function-like** | `sql!(SELECT …)` | `sqlx::query!`, `html!` |

The helper crates are `syn` (parse tokens to an AST), `quote` (build tokens from templates) and `proc-macro2`.
Writing one is a good next project once you're comfortable with declarative macros.

## 3. Built-in macros worth knowing

`vec!` `format!` `println!/eprintln!/write!` `assert!/assert_eq!/debug_assert!` `matches!` `dbg!` (prints expr, value, file:line)
`todo!/unimplemented!/unreachable!` `concat!` `stringify!` `include_str!/include_bytes!` `env!/option_env!` `cfg!` `line!/file!/module_path!`.

---

# Part B — Unsafe Rust

> **`unsafe` doesn't turn off the borrow checker or the type system.** It unlocks a *short list* of extra
> abilities, in exchange for **you** promising to uphold invariants the compiler can't verify.

## 4. The five unsafe superpowers

Inside an `unsafe` block (or `unsafe fn`) you may:

1. **Dereference a raw pointer** (`*const T` / `*mut T`)
2. **Call an `unsafe` function** or method (including C functions via FFI)
3. **Access or modify a mutable `static`**
4. **Implement an `unsafe` trait** (`unsafe impl Send for X {}`)
5. **Access fields of a `union`**

Everything else — including all the borrow rules for ordinary references — still applies.

```rust
let mut n = 5;
let r1 = &raw const n;          // creating raw pointers is SAFE
let r2 = &raw mut n;
unsafe {                        // dereferencing them is not
    *r2 += 1;
    println!("{}", *r1);
}
```

## 5. Raw pointers

* May be null, dangling, unaligned, or alias each other; no lifetime, no auto-drop.
* Pointer arithmetic: `p.add(i)`, `p.offset(i)`, `p.cast::<U>()`, `ptr::read/write/copy/swap`.
* Slices from raw parts: `std::slice::from_raw_parts(ptr, len)` / `_mut`.

## 6. The golden rule: build **safe abstractions** over unsafe code

The standard library is full of `unsafe` internally (`Vec`, `Rc`, `Mutex`, `split_at_mut`…) but exposes **safe** APIs.
Do the same:

```rust
pub fn split_at_mut(slice: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = slice.len();
    let ptr = slice.as_mut_ptr();
    assert!(mid <= len);                         // 1. establish the invariants in *safe* code...
    unsafe {                                     // 2. ...keep the unsafe block tiny...
        (slice::from_raw_parts_mut(ptr, mid),    //    the two halves never overlap, so no aliasing &mut
         slice::from_raw_parts_mut(ptr.add(mid), len - mid))
    }
}
```

Checklist for every `unsafe` block:

* Write a `// SAFETY:` comment stating *why* each requirement holds.
* Document `unsafe fn`s with a `# Safety` section listing what callers must guarantee.
* Keep blocks minimal; test with **Miri** (`cargo +nightly miri test`) which detects most UB at runtime.
* Edition 2024 enables `unsafe_op_in_unsafe_fn`: even inside an `unsafe fn` you wrap unsafe operations in `unsafe { }`.

## 7. Undefined behaviour (UB) — what you promise not to do

Dangling/null/unaligned dereference · data races · breaking aliasing rules (`&mut` aliasing, mutating through `&`
without `UnsafeCell`) · invalid values (`bool` ≠ 0/1, invalid `char`, uninit memory read, out-of-range enum discriminant) ·
double free / use after free · calling a function through the wrong ABI/signature · violating a trait's `unsafe` contract.

UB isn't "a crash": the optimiser assumes it never happens, so it can silently miscompile *surrounding* code.

## 8. FFI — calling C

```rust
use std::ffi::{c_char, CString};

unsafe extern "C" {                          // 2024 edition: extern blocks are `unsafe extern`
    pub safe fn abs(x: i32) -> i32;          // you may mark individually-safe functions `safe`
    pub fn strlen(s: *const c_char) -> usize;
}

let s = CString::new("hello").unwrap();      // NUL-terminated
let n = unsafe { strlen(s.as_ptr()) };       // SAFETY: valid, NUL-terminated pointer for the call
```

Expose Rust to C with `#[unsafe(no_mangle)] pub extern "C" fn ...` and `#[repr(C)]` structs.
`bindgen` generates Rust declarations from C headers; `cbindgen` does the reverse; `cxx`/`pyo3`/`napi` cover C++/Python/Node.

## 9. Other unsafe tools

| Tool | Purpose |
|------|---------|
| `unsafe trait` / `unsafe impl` | marker contracts (`Send`, `Sync`, `GlobalAlloc`) |
| `union` | overlapping fields (FFI, bit tricks) |
| `static mut` | global mutable state — **avoid**; use `AtomicX`, `Mutex`, `OnceLock`. (2024 forbids taking references to it.) |
| `MaybeUninit<T>` | build values piecewise without UB |
| `ManuallyDrop<T>` | suppress automatic `Drop` |
| `mem::transmute` | reinterpret bits — a last resort; prefer `from_bits`/`to_bits`, `as`, `bytemuck` |
| `#[repr(C)]`, `#[repr(transparent)]`, `#[repr(u8)]` | layout guarantees |

## 10. When to use `unsafe`

* **Almost never in application code.** Reach for safe abstractions first; most "I need unsafe for speed" instincts are wrong.
* Legitimate: FFI, implementing core data structures, hardware/OS access, proven-hot inner loops after profiling.
* If a crate already encapsulates it soundly (`bytemuck`, `memmap2`, `crossbeam`…), use that instead.

## Examples

| File | Shows |
|------|-------|
| [`examples/macros.rs`](examples/macros.rs) | expr/ident/ty fragments, repetition, recursion, DSL arms, hygiene, item-generating macros |
| [`examples/unsafe_basics.rs`](examples/unsafe_basics.rs) | raw pointers, `unsafe fn`, safe wrapper, FFI, `union`, `MaybeUninit`, `static mut`, `unsafe trait` |

## Exercises

```bash
cargo test -p m13_macros_unsafe
```

Macros: `max_of!`, `hashmap!`, `count!`  ·  Unsafe: `my_split_at_mut`, `sum_via_pointer`, `read_at` + `safe_read`, `reverse_in_place_raw`.

> Bonus: run the unsafe tests under Miri to see the checker work —
> `rustup +nightly component add miri && cargo +nightly miri test -p m13_macros_unsafe --features solutions`.

## Check your understanding

<details><summary>1. Why does <code>square!(1 + 2)</code> give 9 in Rust but 5 with a C <code>#define</code>?</summary>

A Rust `expr` fragment is parsed into a single syntax-tree node and substituted as a unit, not pasted as text, so precedence is preserved: `(1+2) * (1+2)`.
</details>

<details><summary>2. Does <code>unsafe</code> disable the borrow checker?</summary>

No. It only permits the five extra operations. Ordinary references inside `unsafe` blocks are still checked.
</details>

<details><summary>3. What makes an abstraction "sound"?</summary>

No sequence of calls to its **safe** API can cause UB, whatever the caller does. If safe code can trigger UB, the abstraction is unsound (a bug in the library).
</details>

<details><summary>4. Why is creating a raw pointer safe but dereferencing it unsafe?</summary>

A pointer value alone can't hurt anything; the danger is in reading/writing through one that might be dangling, null, unaligned or aliased.
</details>
