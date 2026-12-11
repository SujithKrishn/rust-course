//! # Module 09: Smart Pointers
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m09_smart_pointers` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m09_smart_pointers --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
