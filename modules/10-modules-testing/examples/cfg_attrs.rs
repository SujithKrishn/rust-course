//! Conditional compilation and everyday attributes.

#![allow(dead_code)]

// `cfg!` is an expression evaluated at compile time.
fn build_kind() -> &'static str {
    if cfg!(debug_assertions) { "debug" } else { "release" }
}

// `#[cfg]` removes the item entirely when the condition is false.
#[cfg(target_os = "macos")]
fn os_name() -> &'static str {
    "macOS"
}

#[cfg(target_os = "linux")]
fn os_name() -> &'static str {
    "Linux"
}

#[cfg(target_os = "windows")]
fn os_name() -> &'static str {
    "Windows"
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn os_name() -> &'static str {
    "something else"
}

// Feature flags from Cargo.toml `[features]` look like `#[cfg(feature = "name")]`.
#[cfg(feature = "solutions")]
fn feature_note() -> &'static str {
    "built with the `solutions` feature"
}

#[cfg(not(feature = "solutions"))]
fn feature_note() -> &'static str {
    "built without the `solutions` feature"
}

/// `#[must_use]` warns when a caller ignores the result.
#[must_use = "the checksum is useless if you drop it"]
fn checksum(data: &[u8]) -> u32 {
    data.iter()
        .fold(0u32, |acc, &b| acc.wrapping_mul(31).wrapping_add(u32::from(b)))
}

/// `#[inline]` hints that the function is worth inlining across crates.
#[inline]
fn square(x: i32) -> i32 {
    x * x
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
}

#[deprecated(since = "0.2.0", note = "use `new_api` instead")]
fn old_api() {}

fn main() {
    println!("build kind : {}", build_kind());
    println!("operating system: {}", os_name());
    println!("{}", feature_note());
    println!("pointer width: {} bits", usize::BITS);
    println!("checksum: {}", checksum(b"hello"));
    println!("square: {}", square(12));

    let mut versions = vec![
        Version { major: 1, minor: 5 },
        Version::default(),
        Version { major: 1, minor: 2 },
    ];
    versions.sort();
    println!("{versions:?}");

    // debug_assert! only runs in debug builds; assert! always runs.
    debug_assert!(versions.len() == 3, "only checked in debug builds");
    assert!(!versions.is_empty());

    // Calling a deprecated function triggers a compiler warning unless allowed.
    #[allow(deprecated)]
    old_api();
}
