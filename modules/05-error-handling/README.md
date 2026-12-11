# Module 05 — Error Handling

> **Goal:** write code that fails gracefully, with errors that are informative and easy to propagate.
> **Time:** ~3 hours · **Run examples:** `cargo run -p m05_error_handling --example custom_error`

Rust has no exceptions. Errors are **values** in the type system, so the compiler makes sure you deal with them.

| Kind | Mechanism | Use when |
|------|-----------|----------|
| **Unrecoverable** — a bug or broken invariant | `panic!`, `unwrap()`, `expect()`, array OOB, `unreachable!()` | continuing is meaningless/unsafe |
| **Recoverable** — expected failure (bad input, missing file, network) | `Result<T, E>` / `Option<T>` | the caller can reasonably react |

## 1. Panics

```rust
panic!("something is deeply wrong");
let v = vec![1]; v[5];                 // panics: index out of bounds
let n: u32 = "x".parse().unwrap();     // panics with the error message
let n: u32 = "x".parse().expect("config port must be a number"); // panics with *your* message
```

A panic unwinds the stack (running destructors) and ends the thread. Set `RUST_BACKTRACE=1` for a trace.
You can set `panic = "abort"` in `Cargo.toml` for smaller binaries.

Rule of thumb: **libraries return errors; applications decide whether to panic.**
`unwrap`/`expect` are fine in tests, examples, prototypes, and where you can *prove* it can't fail.

## 2. `Result<T, E>`

```rust
enum Result<T, E> { Ok(T), Err(E) }

fn parse_port(s: &str) -> Result<u16, std::num::ParseIntError> {
    s.trim().parse::<u16>()
}

match parse_port("8080") {
    Ok(p)  => println!("port {p}"),
    Err(e) => eprintln!("bad port: {e}"),
}
```

`Result` is `#[must_use]`: ignoring one is a compiler warning.

### Combinators

| Method | What it does |
|--------|--------------|
| `map(f)` / `map_err(f)` | transform the `Ok` / the `Err` |
| `and_then(f)` | chain another fallible step (flat-map) |
| `or_else(f)` | recover from an error |
| `unwrap_or(d)`, `unwrap_or_else(f)`, `unwrap_or_default()` | fallback value |
| `ok()` / `err()` | convert to `Option` |
| `is_ok()` / `is_err()` / `is_ok_and(p)` | queries |
| `ok_or(e)` / `ok_or_else(f)` *(on `Option`)* | convert `Option` → `Result` |
| `transpose()` | `Option<Result<T,E>>` ⇄ `Result<Option<T>,E>` |

## 3. The `?` operator

`?` unwraps `Ok`/`Some`, or **returns early** with the error (converting it with `From::from`):

```rust
use std::{fs, io};

fn read_username() -> Result<String, io::Error> {
    let text = fs::read_to_string("username.txt")?;   // on Err: return Err(e)
    Ok(text.trim().to_string())
}

fn first_char_upper(s: &str) -> Option<char> {
    let c = s.chars().next()?;                         // works on Option in Option-returning fns
    c.to_uppercase().next()
}
```

`main` may return `Result` too, so `?` works there; an `Err` prints `Error: {e:?}` and exits with code 1:

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let n: i32 = "42".parse()?;
    println!("{n}");
    Ok(())
}
```

### Collecting a `Result`

```rust
let nums: Result<Vec<i32>, _> = ["1", "2", "x"].iter().map(|s| s.parse::<i32>()).collect();
// Err(ParseIntError) — stops at the first failure
let total: Result<i32, _> = ["1", "2"].iter().map(|s| s.parse::<i32>()).sum();
```

## 4. Designing your own error types

A good error type:

1. is an `enum` with one variant per failure *cause*,
2. implements `Display` (human message) and `std::error::Error`,
3. exposes the underlying cause via `source()`,
4. converts from lower-level errors with `From`, so `?` just works.

```rust
use std::{error::Error, fmt, num::ParseIntError};

#[derive(Debug)]
enum ConfigError {
    Missing(&'static str),
    BadNumber(ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Missing(key) => write!(f, "missing key `{key}`"),
            ConfigError::BadNumber(e) => write!(f, "invalid number: {e}"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::BadNumber(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self { ConfigError::BadNumber(e) }
}
```

### `Box<dyn Error>`

When you just want "any error" (applications, scripts, quick tools) return `Box<dyn Error>`.
Any `E: Error` converts into it via `?`, and so do `&str`/`String` (`Err("oops".into())`).
You lose the ability to `match` on the concrete type (you can still `downcast_ref`).

### The ecosystem

Hand-writing `Display`/`From` gets repetitive. In real projects:

* [`thiserror`](https://docs.rs/thiserror) — derive macro for **library** error enums.
* [`anyhow`](https://docs.rs/anyhow) — `anyhow::Result<T>` + `.context("while doing X")` for **application** code.
* [`miette`](https://docs.rs/miette) / [`eyre`](https://docs.rs/eyre) — fancy diagnostics/reports.

Learn the manual way first (this module), then use the crates to save keystrokes.

## 5. Guidelines

* Return `Result`/`Option`; don't print-and-continue inside library code.
* Make errors **actionable**: say what failed, with what input, and why (`source()` chain).
* Prefer a dedicated error enum per module/crate over `String` errors — callers can `match` on it.
* `Option` = "absence is normal", `Result` = "something went wrong".
* Don't swallow errors with `let _ = ...` unless you've decided that's acceptable (and say why in a comment).
* Use `expect("why this can't fail")` rather than bare `unwrap()` to document invariants.

## Examples

| File | Shows |
|------|-------|
| [`examples/result_basics.rs`](examples/result_basics.rs) | `match`, combinators, `Option` ⇄ `Result`, `collect` |
| [`examples/question_mark.rs`](examples/question_mark.rs) | `?` with `Option`, `Result`, files, `main -> Result` |
| [`examples/custom_error.rs`](examples/custom_error.rs) | `Display`, `Error`, `From`, `source()` chains |

## Exercises

```bash
cargo test -p m05_error_handling
```

1. `parse_positive` — `Result<u32, String>`
2. `parse_percentage` — your own `PercentError` enum with `Display` + `Error`
3. `sum_strs` — `collect`/`sum` into a `Result`
4. `first_even_square` — `Option` combinators
5. `divide` — distinguish two failure modes with checked arithmetic
6. `parse_kv` + `load_total` — `From`, `?`, and `Box<dyn Error>`

## Check your understanding

<details><summary>1. What does <code>?</code> do on an <code>Err(e)</code> when the function returns <code>Result&lt;T, MyError&gt;</code>?</summary>

Returns `Err(MyError::from(e))` immediately. That's why implementing `From<LowerError> for MyError` makes `?` ergonomic.
</details>

<details><summary>2. When should a function return <code>Option</code> instead of <code>Result</code>?</summary>

When the only "failure" is absence and there's no useful reason to report (`HashMap::get`, `Iterator::next`, `slice.first()`).
</details>

<details><summary>3. Why does <code>fn main() -&gt; Result&lt;(), Box&lt;dyn Error&gt;&gt;</code> accept both <code>io::Error</code> and <code>ParseIntError</code> with <code>?</code>?</summary>

`impl<E: Error> From<E> for Box<dyn Error>` exists, so `?`'s implicit `From::from` boxes either one.
</details>

<details><summary>4. <code>unwrap()</code> vs <code>expect()</code>?</summary>

Both panic on `None`/`Err`. `expect` lets you attach a message explaining the broken assumption.
</details>
