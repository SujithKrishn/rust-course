//! # Module 06: Generics and Traits
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m06_generics_traits` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m06_generics_traits --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
