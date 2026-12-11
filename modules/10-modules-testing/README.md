# Module 10 — Modules, Crates, Testing and Documentation

> **Goal:** organise real projects, test them thoroughly, and document them so `cargo doc` produces something useful.
> **Time:** ~3 hours · **Run examples:** `cargo run -p m10_modules_testing --example modules`

## 1. Packages, crates, modules

| Term | Meaning |
|------|---------|
| **Package** | what `Cargo.toml` describes; contains ≥1 crate |
| **Crate** | a compilation unit: a **binary** (`src/main.rs`, `src/bin/*.rs`) or a **library** (`src/lib.rs`) |
| **Module** | a namespace *inside* a crate; controls organisation and privacy |
| **Workspace** | several packages sharing one `Cargo.lock` and `target/` (this very repo is one!) |

## 2. Modules and paths

```rust
mod garden {                       // inline module
    pub mod vegetables {           // `pub` makes it reachable from outside `garden`
        #[derive(Debug)]
        pub struct Asparagus { pub plot: u8, secret: u8 }   // private field => can't construct outside
        impl Asparagus { pub fn new() -> Self { Self { plot: 1, secret: 7 } } }
    }
    fn tend() {}                   // private: visible in `garden` and its children only
}

use garden::vegetables::Asparagus;          // bring a name into scope
let a = Asparagus::new();
```

* **Absolute paths:** `crate::garden::vegetables::Asparagus`.
* **Relative paths:** `self::`, `super::` (parent module).
* **Everything is private by default**, and privacy flows *downwards*: children can see their ancestors' private items,
  ancestors cannot see their children's.
* Visibility levels: `pub`, `pub(crate)`, `pub(super)`, `pub(in crate::path)`, and the default (private to the current module).
* A `pub` struct's fields are *individually* private by default; a `pub enum`'s variants are all public.

### `use` conveniences

```rust
use std::collections::{HashMap, HashSet};     // nested paths
use std::io::{self, Write};                   // `self` imports the module itself too
use std::fmt::Result as FmtResult;            // rename
use std::collections::*;                      // glob (avoid, except preludes and `use super::*` in tests)
pub use self::shapes::Circle;                 // RE-EXPORT: shape your public API independently of file layout
```

Idiom: import **functions' parent module** (`use std::fs; fs::read_to_string(..)`) but import **types directly**
(`use std::collections::HashMap;`).

### Splitting into files

```
src/
├── lib.rs            // declares:  pub mod network;  mod util;
├── network.rs        // contents of `mod network`
├── network/          // (optional) submodules of network:
│   └── tcp.rs        //   `pub mod tcp;` declared inside network.rs
└── util.rs
```

`mod foo;` tells the compiler "load `foo.rs` or `foo/mod.rs` here". It's a declaration, **not** an import:
you write it once, in the parent.

## 3. Cargo essentials

```toml
[package]
name = "myapp"
version = "0.1.0"
edition = "2024"

[dependencies]
serde = { version = "1", features = ["derive"] }
rand = "0.9"                       # caret semantics: ^0.9 => >=0.9.0, <0.10.0

[dev-dependencies]                 # only for tests/examples/benches
pretty_assertions = "1"

[features]
default = []
fancy = ["dep:colored"]            # optional functionality, enabled with --features fancy

[profile.release]
lto = true
codegen-units = 1
```

| Command | What it does |
|---------|--------------|
| `cargo new/init` | create a package |
| `cargo check` | type-check only (fast!) |
| `cargo build [--release]` | compile |
| `cargo run [-p crate] [--example name]` | build and run |
| `cargo test` | unit + integration + doc tests |
| `cargo fmt` / `cargo clippy` | format / lint |
| `cargo doc --open` | build & open HTML docs |
| `cargo add/remove <crate>` | edit dependencies |
| `cargo tree` | dependency graph |
| `cargo update` | refresh `Cargo.lock` |
| `cargo bench` | benchmarks (use `criterion` on stable) |

Commit `Cargo.lock` for binaries; libraries traditionally may leave it out (this repo commits it for reproducibility).

## 4. Testing

Rust has first-class testing: three kinds, all run with `cargo test`.

### Unit tests — next to the code

```rust
pub fn add(a: i32, b: i32) -> i32 { a + b }

#[cfg(test)]                       // compiled only for `cargo test`
mod tests {
    use super::*;                  // see the parent's private items too

    #[test]
    fn adds() { assert_eq!(add(2, 2), 4); }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn panics() { let _ = 1 / (add(0, 0)); }

    #[test]
    fn with_result() -> Result<(), String> {      // `?` works inside tests
        let n: i32 = "5".parse().map_err(|e| format!("{e}"))?;
        assert_eq!(n, 5);
        Ok(())
    }

    #[test]
    #[ignore = "slow"]             // run with: cargo test -- --ignored
    fn slow() {}
}
```

Assertion macros: `assert!`, `assert_eq!`, `assert_ne!` (all accept a custom message: `assert!(x > 0, "x was {x}")`),
`debug_assert!` (only in debug builds).

### Integration tests — `tests/` directory

Each file in `tests/` is its **own crate** that uses your library through its *public API only*.
(That's exactly how this course's exercise tests work.) Shared helpers go in `tests/common/mod.rs`.

### Doc tests — examples in your documentation

Every fenced Rust block in a `///` comment is compiled **and run**, so docs can never silently rot:

```rust
/// Adds two numbers.
///
/// ```
/// assert_eq!(mylib::add(2, 3), 5);
/// ```
pub fn add(a: i32, b: i32) -> i32 { a + b }
```

Annotate blocks with ` ```no_run `, ` ```ignore `, ` ```should_panic `, ` ```compile_fail `; hide setup lines with a leading `# `.

### Running tests

```bash
cargo test                       # everything
cargo test parse                 # only tests whose name contains "parse"
cargo test -p m10_modules_testing --lib        # unit tests of one crate
cargo test --doc                 # doc tests only
cargo test -- --nocapture        # show println! output
cargo test -- --test-threads=1   # serialise (tests run in parallel by default!)
cargo test -- --ignored          # run the #[ignore]d ones
```

### Testing tips

* Tests run **in parallel** threads — don't share mutable global state or fixed temp file names.
* Test behaviour, not implementation; one logical assertion per test, descriptive names (`rejects_empty_input`).
* Property-based testing: [`proptest`](https://docs.rs/proptest), [`quickcheck`](https://docs.rs/quickcheck).
* Snapshot testing: [`insta`](https://docs.rs/insta). Mocking: [`mockall`](https://docs.rs/mockall) — or just design with traits and write a fake.
* Coverage: `cargo llvm-cov`. Fuzzing: `cargo fuzz`. Undefined-behaviour checks: `cargo +nightly miri test`.

## 5. Documentation

```rust
//! Crate- or module-level docs (inner doc comment, at the top of lib.rs / a module).

/// Outer doc comment for the *next* item. Supports Markdown.
///
/// # Examples          <- conventional section names: Examples, Errors, Panics, Safety
///
/// ```
/// let s = mycrate::shout("hi");
/// assert_eq!(s, "HI!");
/// ```
///
/// # Errors
/// Returns [`ParseError`] if the input is empty.      // intra-doc link
pub fn shout(s: &str) -> String { /* .. */ }
```

* `cargo doc --open` renders it; docs.rs does the same for every published crate.
* `#![warn(missing_docs)]` at the top of `lib.rs` nags you about undocumented public items.
* Document **Errors**, **Panics** and **Safety** (for `unsafe fn`) explicitly.

## 6. Code quality tooling

* `cargo fmt` — the formatter (`rustfmt`). Everyone uses the default style, so there are no style debates.
* `cargo clippy` — hundreds of lints (`cargo clippy -- -D warnings` in CI).
* `cargo audit` / `cargo deny` — vulnerability and licence checks for dependencies.
* **SemVer:** `0.y.z` = anything may break on `y`; `>=1.0` = breaking changes need a major bump. `cargo semver-checks` can verify it.
* **Publishing:** `cargo publish` (needs a crates.io token); fill in `description`, `license`, `repository` in `Cargo.toml`.

## Examples

| File | Shows |
|------|-------|
| [`examples/modules.rs`](examples/modules.rs) | nested modules, privacy, `pub(crate)`, `super`, `use`, re-exports |
| [`examples/cfg_attrs.rs`](examples/cfg_attrs.rs) | `cfg!`, `#[cfg]`, `debug_assertions`, `#[derive]`/`#[allow]`/`#[must_use]`/`#[inline]` attributes |

## Exercises

```bash
cargo test -p m10_modules_testing          # unit + integration + doc tests
```

1. `text::slugify` / `text::truncate` — a module with doc tests
2. `stats::{mean, median, mode}` — a module with a *private* helper
3. `bank::Account` — encapsulation: private fields, public methods, an error type
4. `is_leap_year` — and read the in-file `#[cfg(test)]` unit tests; add a few of your own!

## Check your understanding

<details><summary>1. What's the difference between <code>mod foo;</code> and <code>use foo::bar;</code>?</summary>

`mod foo;` declares that module `foo` exists (and loads its file) — once, in the parent. `use` merely brings a name into the current scope.
</details>

<details><summary>2. Why is <code>#[cfg(test)]</code> used on the unit-test module?</summary>

So test code (and its dev-dependencies) is compiled only under `cargo test` and never ends up in your release binary.
</details>

<details><summary>3. How do integration tests differ from unit tests?</summary>

They live in `tests/`, are separate crates, and can only call your **public** API. Unit tests live beside the code and can reach private items via `use super::*`.
</details>

<details><summary>4. What does a doc test buy you?</summary>

Executable documentation: the examples are compiled and run in `cargo test`, so they can't drift out of date.
</details>
