//! # Module 03: Structs, Enums and Pattern Matching
//!
//! Your exercises live in `src/exercises.rs`. Run the tests with
//! `cargo test -p m03_structs_enums` and make them pass.
//! Stuck? The reference answers are in `src/solutions.rs`
//! (`cargo test -p m03_structs_enums --features solutions`).

#[cfg(not(feature = "solutions"))]
pub mod exercises;

#[cfg(feature = "solutions")]
#[path = "solutions.rs"]
pub mod exercises;
