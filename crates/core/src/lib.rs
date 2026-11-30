//! Équilibre: game theory building blocks, pure, deterministic and tested.
//! No dependency on any platform or external service.

pub mod keynes;
pub mod normal_form;
pub mod table;

/// Runs the Rust examples of the README as doc-tests, so they cannot drift from the code.
#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
pub struct ReadmeDoctests;
