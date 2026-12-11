# 🦀 Rust, from zero to confident

A hands-on, self-paced **Rust course**: 15 modules of in-depth lessons, runnable examples, and **test-driven exercises**
that go from "what is `cargo`?" to ownership, traits, concurrency, async, macros, `unsafe` — and a capstone project.

[![CI](https://github.com/SujithKrishn/rust-course/actions/workflows/ci.yml/badge.svg)](https://github.com/SujithKrishn/rust-course/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/rust-1.85%2B-orange)
![License](https://img.shields.io/badge/license-MIT-blue)

> **How it works:** read a module's `README.md`, run its examples, then make its failing tests pass.
> The compiler is your teacher — you'll learn to read its (excellent) error messages from day one.

---

## Quick start

```bash
# 1. Install Rust (https://rustup.rs) — Rust 1.85+ is required (edition 2024)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Get the course
git clone https://github.com/SujithKrishn/rust-course.git
cd rust-course

# 3. Run your first example
cargo run -p m00_getting_started
cargo run -p m01_basics --example variables

# 4. Start the first exercises: the tests FAIL until you implement them
cargo test -p m01_basics
```

Then open `modules/01-basics/src/exercises.rs`, replace each `todo!()`, and re-run the tests until they're green. 🟢

## The syllabus

| # | Module | You will learn | Time |
|---|--------|----------------|------|
| 00 | [Getting started](modules/00-getting-started/README.md) | rustup, Cargo, the toolchain, reading errors, how to use this course | 1 h |
| 01 | [Basics](modules/01-basics/README.md) | variables, types, functions, control flow | 2–3 h |
| 02 | [Ownership & borrowing](modules/02-ownership/README.md) | move semantics, references, the borrow checker, slices | 3–4 h |
| 03 | [Structs, enums, patterns](modules/03-structs-enums/README.md) | modelling data, methods, `Option`, `match`, `if let`, `let else` | 3 h |
| 04 | [Collections & strings](modules/04-collections/README.md) | `Vec`, `String`/UTF-8, `HashMap`, `BTreeMap`, sets, heaps | 3 h |
| 05 | [Error handling](modules/05-error-handling/README.md) | `Result`, `?`, custom errors, `From`, `Box<dyn Error>` | 3 h |
| 06 | [Generics & traits](modules/06-generics-traits/README.md) | generics, traits, trait objects, operator overloading | 4 h |
| 07 | [Lifetimes](modules/07-lifetimes/README.md) | annotations, elision, borrowing structs, zero-copy parsing | 3 h |
| 08 | [Closures & iterators](modules/08-closures-iterators/README.md) | `Fn` traits, iterator adaptors, custom iterators | 4 h |
| 09 | [Smart pointers](modules/09-smart-pointers/README.md) | `Box`, `Rc`, `RefCell`, `Weak`, `Drop`, `Cow` | 4 h |
| 10 | [Modules, testing & docs](modules/10-modules-testing/README.md) | crates, privacy, unit/integration/doc tests, rustdoc, Cargo | 3 h |
| 11 | [Concurrency](modules/11-concurrency/README.md) | threads, channels, `Mutex`, `Arc`, atomics, `Send`/`Sync` | 4 h |
| 12 | [Async Rust](modules/12-async/README.md) | futures, `async`/`.await`, Tokio, `select!`, channels | 4 h |
| 13 | [Macros & unsafe](modules/13-macros-unsafe/README.md) | `macro_rules!`, proc-macro overview, raw pointers, FFI, safe abstractions | 4 h |
| 14 | [**Capstone: `rgrep`**](modules/14-capstone-rgrep/README.md) | build a real CLI tool end-to-end, with tests | a weekend |

Roughly **50 hours** of focused work. A suggested 8-week schedule is in [`docs/study-plan.md`](docs/study-plan.md).

### Prerequisites

You should be comfortable with *one* other programming language (variables, functions, loops, basic data
structures). No systems-programming background needed — the course explains stack/heap, pointers and threads as it goes.

## How each module is laid out

```
modules/NN-topic/
├── README.md            # the lesson: concepts, code, pitfalls, a quiz at the end
├── examples/*.rs        # runnable, heavily commented programs:  cargo run -p <crate> --example <name>
├── src/exercises.rs     # YOUR WORK: functions stubbed with todo!()
├── src/solutions.rs     # reference answers (peek only when stuck!)
└── tests/exercises.rs   # the tests that check your work
```

### Working through the exercises

```bash
cargo test -p m02_ownership                       # your code: starts RED
cargo test -p m02_ownership first_word            # run one test by name
cargo test -p m02_ownership -- --nocapture        # see println! output
cargo test -p m02_ownership --features solutions  # run the tests against the reference solutions
./scripts/progress.sh                             # a scoreboard across all modules
```

`todo!()` makes a function compile but panic when called, so a fresh checkout **builds** and the tests **fail**
until you implement things — just like test-driven development.

**Stuck?** In order: re-read the lesson → read the compiler error *slowly* → check the hint in the doc comment →
look at the matching example → only then open `src/solutions.rs`. Struggling a little is how Rust sticks.

### A word on Cargo features

The `solutions` feature swaps `exercises.rs` for `solutions.rs` at compile time. CI uses it to prove that
every exercise is solvable and every test is correct, and `cargo check` proves the starter code compiles.

## Extra material

| | |
|---|---|
| [`docs/cheatsheet.md`](docs/cheatsheet.md) | one-page syntax and API quick reference |
| [`docs/compiler-errors.md`](docs/compiler-errors.md) | the 12 errors every beginner hits, what they mean, and how to fix them |
| [`docs/study-plan.md`](docs/study-plan.md) | an 8-week schedule and a progress checklist |
| [`docs/resources.md`](docs/resources.md) | books, videos, practice sites, crates and communities |

## Repository layout

```
.
├── Cargo.toml            # a Cargo *workspace*: every module is a crate
├── modules/              # the course
├── docs/                 # cheatsheet, error guide, study plan, resources
├── scripts/progress.sh   # scoreboard
└── .github/workflows/    # CI: fmt, clippy, solutions pass, starter code compiles
```

## Contributing / feedback

Found a typo, an unclear explanation, or an exercise whose tests are too strict? Please open an issue or PR.
Run `cargo fmt --all` and `cargo test --workspace --all-features` before submitting.

## License

[MIT](LICENSE). Use it, fork it, teach with it.
