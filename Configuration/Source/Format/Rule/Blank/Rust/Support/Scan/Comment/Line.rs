//! # Format::Rule::Blank::Rust::Comment::Line: Whether `Line` is a comment or a comment continuation.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Line` is a comment or a comment continuation.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust::Comment`; the parent module owns
//!   the shared contract.

/// Whether `Line` is a comment or a comment continuation.
pub fn Fn(Line:&str) -> bool {

	let Trimmed = Line.trim_start();

	Trimmed.starts_with("//")

		|| Trimmed.starts_with("/*")

		|| Trimmed.starts_with('*')
}
