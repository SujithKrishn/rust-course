//! A hand-written error type: `Display`, `Error`, `From` and `source()` chains.

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    MissingKey(&'static str),
    BadNumber { key: &'static str, source: ParseIntError },
    OutOfRange { key: &'static str, value: u32, max: u32 },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingKey(k) => write!(f, "missing key `{k}`"),
            ConfigError::BadNumber { key, .. } => write!(f, "key `{key}` is not a valid number"),
            ConfigError::OutOfRange { key, value, max } => {
                write!(f, "key `{key}` = {value} exceeds the maximum of {max}")
            }
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::BadNumber { source, .. } => Some(source),
            _ => None,
        }
    }
}

fn lookup<'a>(config: &'a [(&str, &str)], key: &'static str) -> Result<&'a str, ConfigError> {
    config
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .ok_or(ConfigError::MissingKey(key))
}

fn port(config: &[(&str, &str)]) -> Result<u32, ConfigError> {
    let raw = lookup(config, "port")?;
    let value: u32 = raw
        .parse()
        .map_err(|source| ConfigError::BadNumber { key: "port", source })?;
    if value > 65_535 {
        return Err(ConfigError::OutOfRange {
            key: "port",
            value,
            max: 65_535,
        });
    }
    Ok(value)
}

/// Print an error and everything that caused it.
fn report(err: &dyn Error) {
    println!("error: {err}");
    let mut cause = err.source();
    while let Some(c) = cause {
        println!("  caused by: {c}");
        cause = c.source();
    }
}

fn main() {
    let configs: [&[(&str, &str)]; 4] = [
        &[("port", "8080")],
        &[("host", "localhost")],
        &[("port", "eighty")],
        &[("port", "70000")],
    ];
    for config in configs {
        match port(config) {
            Ok(p) => println!("port = {p}"),
            Err(e) => report(&e),
        }
    }
}
