# Study plan

Consistency beats intensity: **45–90 minutes a day, 5 days a week** is plenty. The plan below takes **8 weeks**
at ~6–7 hours per week. Slow down for Module 02 (ownership) — it's worth it.

| Week | Modules | Milestone |
|------|---------|-----------|
| 1 | 00 Getting started · 01 Basics · start 02 | toolchain works; you can write loops, functions and read simple errors |
| 2 | 02 Ownership · 03 Structs/enums | you can explain *why* a move or borrow error happened |
| 3 | 04 Collections · 05 Errors | you handle failure with `Result` and `?` instead of panicking |
| 4 | 06 Generics/traits · 07 Lifetimes | you can write a generic function and annotate a borrowing struct |
| 5 | 08 Closures/iterators · 09 Smart pointers | you reach for iterator chains and know `Box`/`Rc`/`RefCell` |
| 6 | 10 Modules/testing · 11 Concurrency | you structure crates, write all three kinds of tests, and share state safely |
| 7 | 12 Async · 13 Macros/unsafe | you can build a small Tokio program and write a `macro_rules!` |
| 8 | 14 Capstone | `rgrep` built *yourself*, plus two stretch goals |

## Weekly rhythm

* **Day 1–2:** read the lesson, run and tweak every example.
* **Day 3–4:** exercises. Don't open `solutions.rs` until your tests are green (or you've been stuck for 30+ minutes).
* **Day 5:** the "Check your understanding" quiz, then explain the module out loud in five minutes.
* **Weekend (optional):** apply it to a mini project of your own.

## Progress checklist

Copy this into your own notes or fork the repo and tick as you go.

- [ ] 00 Getting started — toolchain installed, warm-up done
- [ ] 01 Basics — `cargo test -p m01_basics` is green
- [ ] 02 Ownership — green · can explain move vs borrow vs clone
- [ ] 03 Structs & enums — green
- [ ] 04 Collections — green
- [ ] 05 Error handling — green · wrote a custom error type
- [ ] 06 Generics & traits — green · can say when to use `dyn Trait`
- [ ] 07 Lifetimes — green · can explain elision
- [ ] 08 Closures & iterators — green · rewrote a loop as an iterator chain
- [ ] 09 Smart pointers — green · can choose between `Rc`, `Arc`, `RefCell`, `Mutex`
- [ ] 10 Modules & testing — green · added a unit test of your own
- [ ] 11 Concurrency — green · explained `Send`/`Sync`
- [ ] 12 Async — green · explained why `thread::sleep` is bad in async
- [ ] 13 Macros & unsafe — green · wrote a `// SAFETY:` comment you believe
- [ ] 14 Capstone — built `rgrep` from scratch · completed ≥ 2 stretch goals

`./scripts/progress.sh` prints a scoreboard for the exercise modules.

## Projects to cement the skills

| Level | Project | Uses |
|-------|---------|------|
| ★ | Temperature/unit converter CLI | modules 01–05 |
| ★ | Todo list with a JSON file (`serde`) | structs, errors, files |
| ★★ | Markdown-to-HTML converter | iterators, `match`, strings |
| ★★ | Multi-threaded web crawler/URL checker | threads or Tokio, channels |
| ★★ | Key-value store with a write-ahead log | traits, errors, `std::fs` |
| ★★★ | HTTP server with `axum` + SQLite (`sqlx`) | async, traits, errors |
| ★★★ | A tiny interpreter (lexer → parser → evaluator) | enums, `Box`, lifetimes, testing |
| ★★★ | Game of Life or a roguelike with `bevy`/`macroquad` | everything |
