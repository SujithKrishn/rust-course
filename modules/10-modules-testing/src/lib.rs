//! # Module 10: Modules, Testing and Documentation
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m10_modules_testing` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m10_modules_testing --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
