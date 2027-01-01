//! # Format::Rule::Blank::Rust::Use::Count: How many times `Character` occurs in `Line`.
//!
//! ## Contract
//!
//! - `Fn`: How many times `Character` occurs in `Line`.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust::Use`; the parent module owns the
//!   shared contract.

/// How many times `Character` occurs in `Line`.
pub fn Fn(Line: &str, Character: char) -> i64 {
	Line.matches(Character).count() as i64
}
