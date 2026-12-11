# Module 14 — Capstone: build `rgrep`

> **Goal:** apply everything you've learned to a real command-line tool: arguments, files, errors, tests, exit codes.
> **Time:** a weekend · **Try it:** `cargo run -p m14_capstone_rgrep -- -in lifetime modules/07-lifetimes/README.md`

`rgrep` is a small `grep`. It's deliberately modest in features and deliberately **complete** in craft:
a library with a thin binary on top, typed errors, lifetimes that avoid copying, I/O abstracted for testing,
documented, with unit, integration, doc and end-to-end tests.

```text
$ rgrep -in lifetime modules/07-lifetimes/README.md | head -3
1:# Module 07 — Lifetimes
3:> **Goal:** read and write lifetime annotations with confidence, and understand *why* the compiler asks for them.
4:> **Time:** ~3 hours · **Run examples:** `cargo run -p m07_lifetimes --example lifetimes`

$ rgrep -c fn modules/01-basics/src/solutions.rs modules/02-ownership/src/solutions.rs
modules/01-basics/src/solutions.rs:6
modules/02-ownership/src/solutions.rs:6

$ git log --oneline | rgrep -i fix
```

## Features

| Flag | Meaning |
|------|---------|
| `-i`, `--ignore-case` | case-insensitive match |
| `-n`, `--line-number` | prefix lines with their number |
| `-c`, `--count` | print only the match count per input |
| `-v`, `--invert-match` | select the lines that do **not** match |
| `-h`, `--help` | usage |
| `--` | end of flags |
| `FILE...` | files to search; none (or `-`) = standard input |

Several files ⇒ output is prefixed with `path:`. Combined short flags work (`-inv`).
Exit status follows grep: **0** matched, **1** no match, **2** error.

## Architecture

```
src/
├── main.rs   # ~40 lines: parse args, wire real stdin/stdout/stderr, map result -> exit code
└── lib.rs
    ├── Config / ConfigError      # parsing:   Vec<String>  ->  Result<Config, ConfigError>
    ├── Match<'a> / search()      # pure core: (&Config, &'a str) -> Vec<Match<'a>>   (no I/O at all)
    └── run() / Summary           # I/O shell: reads inputs, prints, reports errors   (generic over BufRead + Write)
tests/
└── cli.rs    # spawns the compiled binary against temp files and pipes
```

The design rule worth stealing — **functional core, imperative shell**:

1. `search` is a pure function of its inputs. It's trivial to test and could be reused by a GUI or a server.
2. `run` is generic over `BufRead`/`Write`, so tests hand it `Cursor`s and `Vec<u8>`s instead of a terminal.
3. `main` is so small it barely needs tests; the end-to-end suite covers it.

### Where each module's lessons show up

| Module | In rgrep |
|--------|----------|
| 02 Ownership | `search` borrows `&str`; nothing is cloned per line |
| 03 Structs & enums | `Config`, `ConfigError`, `Summary` |
| 05 Errors | `ConfigError` with `Display`+`Error`; `io::Result` and `?` in `run` |
| 06 Traits & generics | `run<R: BufRead, W: Write, E: Write>` |
| 07 Lifetimes | `Match<'a>` points *into* the text it came from |
| 08 Iterators | `search` is a single `lines().enumerate().filter_map(...).collect()` |
| 10 Testing | inline unit tests, doc tests on `search`/`Config::parse`, `tests/cli.rs` |

## Build it yourself first (recommended)

Reading a finished solution teaches far less than building it. Make a fresh crate and let the tests drive you:

```bash
cargo new my-rgrep && cd my-rgrep
```

Work through these milestones, writing a test *before* each one (the tests in this module are a ready-made spec):

1. **`search` with a literal pattern** — `fn search<'a>(pattern: &str, text: &'a str) -> Vec<&'a str>`. Why `'a`?
2. **Line numbers** — change the return type to a struct `Match<'a> { line_number, line }`.
3. **`-i`** — normalise case once for the needle, per line for the haystack.
4. **`-v`** — one tiny boolean comparison, no new loop.
5. **`Config::parse`** — start with just `PATTERN FILE`, then add flags one at a time. Return a typed error enum, not a `String`.
6. **`run` over stdin** — use `io::stdin().lock()`, then refactor to take `impl BufRead` so you can test with `Cursor`.
7. **Files** — `fs::read_to_string`; report failures to stderr but keep going; decide the exit code.
8. **Several files** — prefix labels; `-c` per file.
9. **`main`** — print usage, map outcomes to `process::exit`. Handle `BrokenPipe` (`rgrep x big.txt | head`).
10. **End-to-end tests** — `env!("CARGO_BIN_EXE_rgrep")` + `std::process::Command`.

When you're stuck, compare with `src/lib.rs` — and notice how little code each step actually needs.

## Stretch goals

Pick a few. Each one exercises a different part of the course.

| Goal | Teaches |
|------|---------|
| **`-w` whole word / `-F` vs regex** — use the [`regex`](https://docs.rs/regex) crate for real patterns | dependencies, `Result<Regex, Error>` in `Config` |
| **Colour the matches** — print the matched span in red with ANSI codes | string slicing on char boundaries (`match_indices`) |
| **`-r` recursive** — walk directories with `std::fs::read_dir` (or `walkdir`) | recursion, `Path`/`PathBuf`, `?` with `io::Error` |
| **Context lines** `-A/-B/-C N` | sliding windows, `VecDeque` |
| **Stream instead of slurp** — `BufRead::lines()` so a 10 GB file uses O(1) memory | lifetimes trade-off: `Match<'a>` becomes owned `String`s — why? |
| **Search files in parallel** — a worker pool or `rayon`; keep output order deterministic | modules 11, `mpsc`, sorting results |
| **Skip binary files** — detect NUL bytes / invalid UTF-8 and handle gracefully | `fs::read` → `String::from_utf8_lossy`, `Cow` |
| **Use `clap`** for argument parsing and generate shell completions | derive macros, ecosystem |
| **Benchmark against real `grep`/`ripgrep`** with `criterion` or `hyperfine` | profiling, `--release`, why ripgrep is so fast (SIMD, `memchr`) |
| **`.gitignore` awareness** via the `ignore` crate | reading other people's crate docs |

## What to do after this course

* Read [**The Rust Book**](https://doc.rust-lang.org/book/) cover to cover if you only skimmed it, then [**Rust by Example**](https://doc.rust-lang.org/rust-by-example/).
* Do [**Rustlings**](https://github.com/rust-lang/rustlings) and the [**Exercism Rust track**](https://exercism.org/tracks/rust) for more drills.
* Read [**Rust for Rustaceans**](https://nostarch.com/rust-rustaceans) and the [**Rustonomicon**](https://doc.rust-lang.org/nomicon/) for depth.
* Build something real: a CLI with `clap`, a web service with `axum`, a game with `bevy`, an embedded blinky with `embassy`.
* Read other people's code — `ripgrep`, `tokio`, `serde`, `clap` are all superb.

## Check your understanding

<details><summary>1. Why does <code>run</code> take <code>impl BufRead</code>/<code>impl Write</code> rather than calling <code>io::stdin()</code> directly?</summary>

So tests can inject in-memory buffers, and so the same logic works with files, sockets or pipes. It's dependency injection via traits.
</details>

<details><summary>2. What is <code>Match&lt;'a&gt;</code>'s lifetime tied to?</summary>

The `text: &'a str` passed to `search`. Each `Match.line` is a slice of that text, so the matches can't outlive it.
</details>

<details><summary>3. Why does <code>main</code> flush the <code>BufWriter</code> before <code>process::exit</code>?</summary>

`process::exit` terminates immediately without running destructors, so a buffered writer would lose its unflushed data.
</details>

<details><summary>4. Why is a missing file an <code>errors += 1</code> instead of an early <code>Err</code> return from <code>run</code>?</summary>

Like grep, one bad input shouldn't prevent searching the rest. `Err` is reserved for failures of the output streams themselves.
</details>
