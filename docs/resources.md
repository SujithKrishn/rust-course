# Resources

## Official, free, excellent

| Resource | What it's for |
|----------|---------------|
| [The Rust Programming Language ("the Book")](https://doc.rust-lang.org/book/) | the canonical tutorial — read alongside this course |
| [Rust by Example](https://doc.rust-lang.org/rust-by-example/) | learn by annotated, runnable snippets |
| [The Standard Library docs](https://doc.rust-lang.org/std/) | you'll live here; learn to love `Iterator`, `Option`, `Vec`, `str` pages |
| [The Cargo Book](https://doc.rust-lang.org/cargo/) | workspaces, features, profiles, publishing |
| [The Rust Reference](https://doc.rust-lang.org/reference/) | precise language semantics |
| [The Rustonomicon](https://doc.rust-lang.org/nomicon/) | `unsafe` Rust and what makes code *sound* |
| [Rust Edition Guide](https://doc.rust-lang.org/edition-guide/) | what changed in 2018 / 2021 / 2024 |
| [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/) | idiomatic public API design |
| [Error index](https://doc.rust-lang.org/error_codes/error-index.html) | every `EXXXX` explained |
| [Rust Playground](https://play.rust-lang.org) | run snippets in the browser, share links, view expanded macros / MIR |

## Practice

* [**Rustlings**](https://github.com/rust-lang/rustlings) — small broken programs to fix.
* [**Exercism — Rust track**](https://exercism.org/tracks/rust) — exercises with human mentoring.
* [**Advent of Code**](https://adventofcode.com) — every December; a superb way to practise iterators and parsing.
* [**Rust Quiz**](https://dtolnay.github.io/rust-quiz/) — tricky "what does this print?" puzzles (once you're comfortable).
* [**Comprehensive Rust**](https://google.github.io/comprehensive-rust/) — Google's multi-day course; great slides and exercises.
* [**Learn Rust With Entirely Too Many Linked Lists**](https://rust-unofficial.github.io/too-many-lists/) — the best way to truly understand ownership and `unsafe`.

## Books (paid / long-form)

* **Programming Rust** (Blandy, Orendorff, Tindall) — thorough and practical.
* **Rust for Rustaceans** (Jon Gjengset) — the intermediate → advanced bridge; API design, async, unsafe, testing.
* **Zero To Production In Rust** (Luca Palmieri) — building a real web service end-to-end.
* **Rust Atomics and Locks** (Mara Bos) — concurrency from first principles (free online).
* **The Little Book of Rust Macros** — everything about `macro_rules!`.
* **Asynchronous Programming in Rust** ("the async book") — official, free.

## Video

* **Jon Gjengset** — "Crust of Rust" deep-dive streams (lifetimes, iterators, smart pointers, atomics, channels…).
* **Let's Get Rusty** — beginner-friendly overviews.
* **No Boilerplate** — short, opinionated, motivating.
* **RustConf / RustNation** talks on YouTube.

## Crates you'll meet quickly

| Need | Crate |
|------|-------|
| serialisation | `serde`, `serde_json`, `toml` |
| CLI arguments | `clap` |
| errors | `thiserror` (libraries), `anyhow` (apps), `miette` |
| async runtime | `tokio` (also `async-std`, `smol`) |
| HTTP client / server | `reqwest` / `axum`, `actix-web`, `hyper` |
| databases | `sqlx`, `diesel`, `rusqlite` |
| logging / tracing | `tracing`, `log` + `env_logger` |
| data parallelism | `rayon` |
| regex | `regex` |
| date & time | `chrono`, `time`, `jiff` |
| random | `rand` |
| testing | `proptest`, `insta`, `mockall`, `criterion` (benchmarks) |
| iterators / collections extras | `itertools`, `indexmap`, `smallvec`, `bytes` |
| terminal UI | `ratatui`, `crossterm`, `indicatif` |
| game dev / GUI / web | `bevy`, `macroquad` / `egui`, `iced`, `tauri` / `leptos`, `yew`, `wasm-bindgen` |

Browse [**crates.io**](https://crates.io), [**lib.rs**](https://lib.rs) (nicer curation) and [**blessed.rs**](https://blessed.rs) (recommended crates by task).

## Tools worth installing later

`cargo-watch` (rebuild on save) · `cargo-expand` (see macro output) · `cargo-edit` · `cargo-nextest` (faster test runner) ·
`cargo-llvm-cov` (coverage) · `cargo-audit` / `cargo-deny` (security & licences) · `cargo-flamegraph` (profiling) ·
`bacon` (background checker) · `miri` (UB detector, nightly) · `just` (task runner).

## Community

* [users.rust-lang.org](https://users.rust-lang.org) — friendly Q&A forum. Post a *minimal* example and the exact error.
* [r/rust](https://reddit.com/r/rust) and [r/learnrust](https://reddit.com/r/learnrust)
* The official Rust Discord and Zulip (`rust-lang.zulipchat.com`)
* [This Week in Rust](https://this-week-in-rust.org) — weekly newsletter
* Stack Overflow tag `[rust]`
