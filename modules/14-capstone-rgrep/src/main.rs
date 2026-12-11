//! The `rgrep` command-line entry point: a thin shell around the library.
//!
//! Keep `main` tiny: parse arguments, wire up the real stdin/stdout/stderr, translate the
//! result into an exit code. All the logic lives in `lib.rs` where it can be unit-tested.

use rgrep::{Config, ConfigError, USAGE};
use std::io::{self, ErrorKind, Write};
use std::process;

fn main() {
    let config = match Config::parse(std::env::args().skip(1)) {
        Ok(config) => config,
        Err(ConfigError::HelpRequested) => {
            println!("{USAGE}");
            return;
        }
        Err(error) => {
            eprintln!("rgrep: {error}\n\n{USAGE}");
            process::exit(2);
        }
    };

    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut err = io::stderr().lock();

    let result = rgrep::run(&config, stdin.lock(), &mut out, &mut err);
    let flushed = out.flush();

    match result.and_then(|summary| flushed.map(|()| summary)) {
        Ok(summary) => process::exit(summary.exit_code()),
        // `rgrep ... | head` closes the pipe early; that is not worth an error message.
        Err(error) if error.kind() == ErrorKind::BrokenPipe => process::exit(0),
        Err(error) => {
            eprintln!("rgrep: {error}");
            process::exit(2);
        }
    }
}
