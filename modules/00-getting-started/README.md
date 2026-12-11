# Module 00 — Getting Started

> **Goal:** a working toolchain, your first program, and a plan for how to learn effectively.
> **Time:** ~1 hour · **Run:** `cargo run -p m00_getting_started -- Ferris`

## 1. Why Rust?

Rust is a systems programming language that gives you **C/C++-level performance** with **memory safety guaranteed
at compile time** — no garbage collector, no null pointer exceptions, no data races (in safe code).

| You get | How |
|---------|-----|
| Memory safety without a GC | the **ownership** system (Module 02) |
| Fearless concurrency | the type system rejects data races (Module 11) |
| Zero-cost abstractions | generics & iterators compile to tight machine code (Modules 06, 08) |
| Great tooling | `cargo`, `rustfmt`, `clippy`, `rust-analyzer`, built-in testing and docs |
| Expressive types | enums with data, pattern matching, traits (Modules 03, 06) |

Typical uses: CLI tools (`ripgrep`, `bat`, `fd`), web services (`axum`, `actix`), WebAssembly, embedded firmware,
game engines, databases (`TiKV`, `SurrealDB`), infrastructure (`Firecracker`, parts of Linux, Android, Windows, AWS).

The trade-off is honest: **the compiler is strict**. You'll "fight the borrow checker" for a week or two; after that it
feels like a pair-programmer who catches your bugs before they exist.

## 2. Install the toolchain

Use **rustup**, the official installer and version manager.

```bash
# macOS / Linux
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
# Windows: download rustup-init.exe from https://rustup.rs

rustc --version        # the compiler
cargo --version        # the build tool & package manager
rustup --version
rustup update          # upgrade to the latest stable whenever you like
```

This course needs **Rust 1.85 or newer** (it uses the 2024 edition).

Useful extras (usually installed by default):

```bash
rustup component add rustfmt clippy rust-src
```

### Editor setup

Install [**rust-analyzer**](https://rust-analyzer.github.io/) in your editor — it provides completion, inline type hints,
go-to-definition and "run test" buttons. VS Code (extension: *rust-analyzer*), IntelliJ/RustRover, Neovim, Helix and Zed all work great.
Turn on **inlay hints** — seeing inferred types inline is a superpower while learning.

No install handy? The [Rust Playground](https://play.rust-lang.org) runs snippets in your browser.

## 3. Hello, Cargo

```bash
cargo new hello          # creates hello/Cargo.toml and hello/src/main.rs
cd hello
cargo run                # compile + run
```

`src/main.rs` already contains:

```rust
fn main() {
    println!("Hello, world!");
}
```

* `fn main()` is the entry point.
* `println!` ends in `!` because it's a **macro**, not a function (Module 13 explains why).
* Statements end with `;`. Blocks use `{ }`. Indentation is for humans (4 spaces by convention).

### A Cargo project

```
hello/
├── Cargo.toml     # manifest: name, version, edition, dependencies
├── Cargo.lock     # exact dependency versions (commit it for apps)
├── src/
│   └── main.rs    # binary crate root  (src/lib.rs would be a library crate)
└── target/        # build output — never commit this (it's in .gitignore)
```

### The commands you'll use every day

| Command | Purpose |
|---------|---------|
| `cargo run` | build and run |
| `cargo check` | type-check without producing a binary — **much faster**, use it constantly |
| `cargo build --release` | optimised build into `target/release/` (use for benchmarks and shipping) |
| `cargo test` | run all tests |
| `cargo fmt` | auto-format your code |
| `cargo clippy` | lints that teach idiomatic Rust |
| `cargo doc --open` | build and open API docs (including your dependencies') |
| `cargo add serde` | add a dependency |

> Debug vs release: `cargo run` compiles in **debug** mode (fast to compile, slow to run, overflow checks on).
> Always use `--release` when measuring performance.

## 4. Learning to read compiler errors

Rust's diagnostics are famously helpful. Read them top to bottom:

```text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:5:20
  |
3 |     let name = String::from("Ferris");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
4 |     let other = name;
  |                 ---- value moved here
5 |     println!("{name}");
  |               ^^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
```

1. The **headline** says what rule you broke, plus an error code (`E0382`).
2. The **labels** point at the exact spots involved (declaration, the move, the later use).
3. The **`help:`** often contains the fix.
4. Run `rustc --explain E0382` for a full essay with examples. See also [`docs/compiler-errors.md`](../../docs/compiler-errors.md).

Fix the **first** error first; later ones are often consequences.

## 5. How to use this course

1. **Read** the module's `README.md` once without worrying about memorising it.
2. **Run** each example and *change* it: break it on purpose, delete a `&`, remove `mut`, and read the error.
3. **Implement** `src/exercises.rs` until `cargo test -p <crate>` is green.
4. **Quiz yourself** with the "Check your understanding" questions at the end of each README.
5. **Compare** with `src/solutions.rs` *after* you've passed — there are often multiple good answers; note the differences.
6. **Re-explain** the module's key idea in your own words (to a rubber duck, a friend, or a blog post).

Tips: type the code, don't paste it; run `cargo check` after every small change; use `cargo clippy` and
`cargo fmt` as free tutors; keep a "things the compiler taught me" note file.

```bash
./scripts/progress.sh      # scoreboard of exercises per module
```

## 6. Warm-up (5 minutes)

1. Run `cargo run -p m00_getting_started` and then `cargo run -p m00_getting_started -- Ada`.
2. Open [`src/main.rs`](src/main.rs). Change the greeting, add a second `println!`, and make it print the number of
   arguments given (`std::env::args().count()`).
3. Deliberately cause an error: remove a semicolon, misspell `println`, call `unknown_function()`. Read each message.
4. Run `cargo doc --open -p m00_getting_started` and browse the generated docs.
5. Run `cargo fmt --all` and `cargo clippy --workspace` — notice they run on the whole workspace.

## Check your understanding

<details><summary>1. What is the difference between <code>cargo check</code> and <code>cargo build</code>?</summary>

`check` only type-checks and borrow-checks (fast, no executable); `build` also generates machine code.
</details>

<details><summary>2. Why does <code>println!</code> end with an exclamation mark?</summary>

It's a macro, which can accept a variable number of arguments and a format string checked at compile time.
</details>

<details><summary>3. When should you use <code>cargo build --release</code>?</summary>

For performance measurements and shipping. Debug builds are unoptimised and include overflow checks.
</details>

<details><summary>4. What does <code>Cargo.lock</code> do?</summary>

It records the exact versions of every dependency resolved, so builds are reproducible.
</details>

**Next:** [Module 01 — Basics](../01-basics/README.md)
