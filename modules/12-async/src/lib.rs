//! # Module 12: Async Rust
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m12_async` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m12_async --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
