//! Using `rgrep` as a *library*: the same engine without any command-line plumbing.

use rgrep::{Config, run, search};
use std::io::Cursor;

fn main() {
    let text = "\
The Rust Programming Language
Fearless concurrency
Zero-cost abstractions
rust-analyzer is great";

    // 1. The pure core: no I/O, just data in and data out.
    let config = Config {
        pattern: "RUST".into(),
        ignore_case: true,
        line_numbers: true,
        ..Config::default()
    };
    for m in search(&config, text) {
        println!("{:>2}: {}", m.line_number, m.line);
    }

    // 2. The I/O shell with in-memory streams.
    let mut out = Vec::new();
    let mut err = Vec::new();
    let summary = run(&config, Cursor::new(text), &mut out, &mut err).unwrap();
    println!("---\n{}", String::from_utf8(out).unwrap());
    println!(
        "matches = {}, errors = {}, exit code = {}",
        summary.matches,
        summary.errors,
        summary.exit_code()
    );

    // 3. Parse a command line from a string slice.
    let parsed = Config::parse(["-vc", "cost"].map(String::from)).unwrap();
    println!("{parsed:?}");
}
