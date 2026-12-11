//! # rgrep — a small `grep` clone
//!
//! The capstone for the course. It pulls together almost everything from modules 01–11:
//!
//! | Concept | Where you'll see it |
//! |---------|---------------------|
//! | structs, enums, `match` (03) | [`Config`], [`ConfigError`], flag parsing |
//! | error handling, `?`, `From` (05) | [`ConfigError`], [`run`] |
//! | traits & generics (06) | [`run`] is generic over `BufRead`/`Write` so it is testable without a terminal |
//! | lifetimes (07) | [`Match<'a>`](Match) borrows lines straight out of the searched text |
//! | iterators & closures (08) | [`search`] is one iterator chain |
//! | modules, testing, docs (10) | this file's unit tests, `tests/cli.rs`, and these doc tests |
//!
//! ```
//! use rgrep::{search, Config};
//!
//! let config = Config { pattern: "rust".into(), ignore_case: true, ..Config::default() };
//! let text = "I love Rust\nPython is fine\nrust never sleeps";
//! let hits = search(&config, text);
//! assert_eq!(hits.len(), 2);
//! assert_eq!(hits[1].line_number, 3);
//! ```

use std::error::Error;
use std::fmt;
use std::fs;
use std::io::{self, BufRead, Read, Write};

/// Text printed for `--help` and after a usage error.
pub const USAGE: &str = "\
Usage: rgrep [OPTIONS] PATTERN [FILE...]

Print the lines of each FILE (or standard input) that contain PATTERN.
Use `-` as a FILE to read standard input explicitly.

Options:
  -i, --ignore-case    case-insensitive matching
  -n, --line-number    prefix each line with its line number
  -c, --count          print only the number of matching lines per file
  -v, --invert-match   select lines that do NOT match
  -h, --help           show this help
      --               treat everything after it as a positional argument

Exit status: 0 if any line matched, 1 if none matched, 2 if an error occurred.";

// ============================================================================ configuration

/// Everything the program needs to know, parsed from the command line.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Config {
    pub pattern: String,
    pub paths: Vec<String>,
    pub ignore_case: bool,
    pub line_numbers: bool,
    pub count_only: bool,
    pub invert: bool,
}

/// Why argument parsing did not produce a [`Config`].
#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    /// No PATTERN was given.
    MissingPattern,
    /// A flag we don't know, e.g. `-x` or `--bogus`.
    UnknownFlag(String),
    /// `-h`/`--help` was requested. Not really an error, but it stops parsing the same way.
    HelpRequested,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingPattern => write!(f, "missing PATTERN"),
            ConfigError::UnknownFlag(flag) => write!(f, "unknown option `{flag}`"),
            ConfigError::HelpRequested => write!(f, "help requested"),
        }
    }
}

impl Error for ConfigError {}

impl Config {
    /// Parse command-line arguments (without the program name).
    ///
    /// * Short flags may be combined: `-in` is `-i -n`.
    /// * `--` ends flag parsing; a lone `-` is an ordinary positional argument (standard input).
    /// * The first positional argument is the pattern, the rest are file paths.
    ///
    /// ```
    /// use rgrep::Config;
    ///
    /// let args = ["-in", "needle", "a.txt", "b.txt"].map(String::from);
    /// let config = Config::parse(args).unwrap();
    /// assert!(config.ignore_case && config.line_numbers);
    /// assert_eq!(config.pattern, "needle");
    /// assert_eq!(config.paths, ["a.txt", "b.txt"]);
    /// ```
    pub fn parse<I>(args: I) -> Result<Config, ConfigError>
    where
        I: IntoIterator<Item = String>,
    {
        let mut config = Config::default();
        let mut positional = Vec::new();
        let mut flags_done = false;

        for arg in args {
            if flags_done || arg == "-" || !arg.starts_with('-') {
                positional.push(arg);
            } else if arg == "--" {
                flags_done = true;
            } else if let Some(long) = arg.strip_prefix("--") {
                match long {
                    "ignore-case" => config.ignore_case = true,
                    "line-number" => config.line_numbers = true,
                    "count" => config.count_only = true,
                    "invert-match" => config.invert = true,
                    "help" => return Err(ConfigError::HelpRequested),
                    _ => return Err(ConfigError::UnknownFlag(arg)),
                }
            } else {
                for flag in arg.chars().skip(1) {
                    match flag {
                        'i' => config.ignore_case = true,
                        'n' => config.line_numbers = true,
                        'c' => config.count_only = true,
                        'v' => config.invert = true,
                        'h' => return Err(ConfigError::HelpRequested),
                        other => return Err(ConfigError::UnknownFlag(format!("-{other}"))),
                    }
                }
            }
        }

        let mut positional = positional.into_iter();
        config.pattern = positional.next().ok_or(ConfigError::MissingPattern)?;
        config.paths = positional.collect();
        Ok(config)
    }
}

// ================================================================================== searching

/// One matching line. It **borrows** from the text that was searched, so no line is ever copied.
#[derive(Debug, PartialEq, Eq)]
pub struct Match<'a> {
    /// 1-based line number.
    pub line_number: usize,
    pub line: &'a str,
}

/// Find every line of `text` that matches `config` (honouring `ignore_case` and `invert`).
pub fn search<'a>(config: &Config, text: &'a str) -> Vec<Match<'a>> {
    let needle = if config.ignore_case {
        config.pattern.to_lowercase()
    } else {
        config.pattern.clone()
    };

    text.lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let contains = if config.ignore_case {
                line.to_lowercase().contains(&needle)
            } else {
                line.contains(&needle)
            };
            // `contains != invert` is "contains" normally and "does not contain" when inverted.
            (contains != config.invert).then_some(Match {
                line_number: index + 1,
                line,
            })
        })
        .collect()
}

// ================================================================================== running

/// What happened during a [`run`]; decides the process exit code like real `grep`.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    /// Total lines matched across all inputs.
    pub matches: usize,
    /// Inputs that could not be read.
    pub errors: usize,
}

impl Summary {
    /// `2` if any input failed, else `0` if something matched, else `1`.
    pub fn exit_code(&self) -> i32 {
        if self.errors > 0 {
            2
        } else if self.matches > 0 {
            0
        } else {
            1
        }
    }
}

/// Search every input named in `config` and write results to `out`.
///
/// * No paths → read `stdin`. A path of `-` also means `stdin`.
/// * With more than one input, each output line is prefixed with `path:`.
/// * Unreadable files are reported on `err` (as `rgrep: path: reason`) and counted in [`Summary::errors`];
///   the remaining inputs are still processed.
/// * `Err` is returned only if writing to `out` or `err` fails.
///
/// Taking `impl BufRead` / `impl Write` instead of the real terminal is what makes this function
/// easy to test: the tests pass in-memory buffers.
pub fn run<R, W, E>(config: &Config, mut stdin: R, out: &mut W, err: &mut E) -> io::Result<Summary>
where
    R: BufRead,
    W: Write,
    E: Write,
{
    let mut summary = Summary::default();

    if config.paths.is_empty() {
        let text = read_all(&mut stdin)?;
        summary.matches += report(config, None, &text, out)?;
        return Ok(summary);
    }

    let show_names = config.paths.len() > 1;
    for path in &config.paths {
        let text = if path == "-" {
            read_all(&mut stdin)
        } else {
            fs::read_to_string(path)
        };
        match text {
            Ok(text) => {
                let label = show_names.then_some(path.as_str());
                summary.matches += report(config, label, &text, out)?;
            }
            Err(error) => {
                writeln!(err, "rgrep: {path}: {error}")?;
                summary.errors += 1;
            }
        }
    }
    Ok(summary)
}

fn read_all(reader: &mut impl Read) -> io::Result<String> {
    let mut text = String::new();
    reader.read_to_string(&mut text)?;
    Ok(text)
}

/// Print the matches (or the count) for one input and return how many lines matched.
fn report<W: Write>(config: &Config, label: Option<&str>, text: &str, out: &mut W) -> io::Result<usize> {
    let matches = search(config, text);

    if config.count_only {
        match label {
            Some(label) => writeln!(out, "{label}:{}", matches.len())?,
            None => writeln!(out, "{}", matches.len())?,
        }
        return Ok(matches.len());
    }

    for m in &matches {
        if let Some(label) = label {
            write!(out, "{label}:")?;
        }
        if config.line_numbers {
            write!(out, "{}:", m.line_number)?;
        }
        writeln!(out, "{}", m.line)?;
    }
    Ok(matches.len())
}

// ======================================================================================= tests

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn config(pattern: &str) -> Config {
        Config {
            pattern: pattern.to_string(),
            ..Config::default()
        }
    }

    const POEM: &str = "Rust is fast,\nRust is safe,\nI use rust each day,\nPython is nice too.";

    // ---- parsing --------------------------------------------------------------------------
    #[test]
    fn parses_pattern_and_paths() {
        let c = Config::parse(args(&["needle", "a.txt", "b.txt"])).unwrap();
        assert_eq!(c.pattern, "needle");
        assert_eq!(c.paths, ["a.txt", "b.txt"]);
        assert!(!c.ignore_case && !c.line_numbers && !c.count_only && !c.invert);
    }

    #[test]
    fn parses_short_long_and_combined_flags() {
        let c = Config::parse(args(&["-i", "--line-number", "-cv", "p"])).unwrap();
        assert!(c.ignore_case && c.line_numbers && c.count_only && c.invert);
        let c = Config::parse(args(&["--ignore-case", "--count", "--invert-match", "p"])).unwrap();
        assert!(c.ignore_case && c.count_only && c.invert && !c.line_numbers);
    }

    #[test]
    fn flags_may_follow_the_pattern() {
        let c = Config::parse(args(&["pat", "file", "-n"])).unwrap();
        assert!(c.line_numbers);
        assert_eq!(c.paths, ["file"]);
    }

    #[test]
    fn double_dash_ends_flags_and_dash_is_positional() {
        let c = Config::parse(args(&["--", "-v", "-"])).unwrap();
        assert_eq!(c.pattern, "-v");
        assert_eq!(c.paths, ["-"]);
        assert!(!c.invert);
    }

    #[test]
    fn reports_bad_input() {
        assert_eq!(Config::parse(args(&[])), Err(ConfigError::MissingPattern));
        assert_eq!(Config::parse(args(&["-i"])), Err(ConfigError::MissingPattern));
        assert_eq!(
            Config::parse(args(&["-x", "p"])),
            Err(ConfigError::UnknownFlag("-x".into()))
        );
        assert_eq!(
            Config::parse(args(&["--bogus", "p"])),
            Err(ConfigError::UnknownFlag("--bogus".into()))
        );
        assert_eq!(Config::parse(args(&["-h"])), Err(ConfigError::HelpRequested));
        assert_eq!(Config::parse(args(&["--help"])), Err(ConfigError::HelpRequested));
        assert_eq!(ConfigError::UnknownFlag("-x".into()).to_string(), "unknown option `-x`");
    }

    // ---- searching ------------------------------------------------------------------------
    #[test]
    fn case_sensitive_by_default() {
        let hits = search(&config("Rust"), POEM);
        let lines: Vec<_> = hits.iter().map(|m| m.line).collect();
        assert_eq!(lines, ["Rust is fast,", "Rust is safe,"]);
    }

    #[test]
    fn ignore_case_finds_all_spellings() {
        let c = Config {
            ignore_case: true,
            ..config("rUsT")
        };
        let numbers: Vec<_> = search(&c, POEM).iter().map(|m| m.line_number).collect();
        assert_eq!(numbers, [1, 2, 3]);
    }

    #[test]
    fn invert_selects_non_matching_lines() {
        let c = Config {
            invert: true,
            ignore_case: true,
            ..config("rust")
        };
        let hits = search(&c, POEM);
        assert_eq!(
            hits,
            [Match {
                line_number: 4,
                line: "Python is nice too."
            }]
        );
    }

    #[test]
    fn empty_pattern_matches_every_line_and_empty_text_has_no_lines() {
        assert_eq!(search(&config(""), POEM).len(), 4);
        assert!(search(&config("x"), "").is_empty());
    }

    #[test]
    fn matches_borrow_from_the_text() {
        let text = String::from("alpha\nbeta");
        let hits = search(&config("beta"), &text);
        assert_eq!(hits[0].line.as_ptr(), text[6..].as_ptr());
    }

    // ---- running --------------------------------------------------------------------------
    fn run_on_stdin(config: &Config, input: &str) -> (String, String, Summary) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let summary = run(config, Cursor::new(input.to_string()), &mut out, &mut err).unwrap();
        (
            String::from_utf8(out).unwrap(),
            String::from_utf8(err).unwrap(),
            summary,
        )
    }

    #[test]
    fn reads_stdin_when_no_paths() {
        let (out, err, summary) = run_on_stdin(&config("is"), POEM);
        assert_eq!(out, "Rust is fast,\nRust is safe,\nPython is nice too.\n");
        assert!(err.is_empty());
        assert_eq!(summary, Summary { matches: 3, errors: 0 });
        assert_eq!(summary.exit_code(), 0);
    }

    #[test]
    fn line_numbers_and_count_output() {
        let c = Config {
            line_numbers: true,
            ..config("Rust")
        };
        assert_eq!(run_on_stdin(&c, POEM).0, "1:Rust is fast,\n2:Rust is safe,\n");
        let c = Config {
            count_only: true,
            ..config("Rust")
        };
        assert_eq!(run_on_stdin(&c, POEM).0, "2\n");
    }

    #[test]
    fn exit_codes() {
        assert_eq!(Summary { matches: 5, errors: 0 }.exit_code(), 0);
        assert_eq!(Summary { matches: 0, errors: 0 }.exit_code(), 1);
        assert_eq!(Summary { matches: 5, errors: 1 }.exit_code(), 2);
        assert_eq!(run_on_stdin(&config("zzz"), POEM).2.exit_code(), 1);
    }

    #[test]
    fn missing_files_are_reported_but_do_not_stop_the_run() {
        let c = Config {
            paths: vec!["/definitely/not/here".into(), "-".into()],
            ..config("safe")
        };
        let (out, err, summary) = run_on_stdin(&c, POEM);
        assert!(err.starts_with("rgrep: /definitely/not/here: "), "stderr was {err:?}");
        assert_eq!(out, "-:Rust is safe,\n"); // two inputs => labelled with the name `-`
        assert_eq!(summary, Summary { matches: 1, errors: 1 });
        assert_eq!(summary.exit_code(), 2);
    }
}
