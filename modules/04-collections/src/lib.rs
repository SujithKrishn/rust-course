//! # Module 04: Collections and Strings
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m04_collections` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m04_collections --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
