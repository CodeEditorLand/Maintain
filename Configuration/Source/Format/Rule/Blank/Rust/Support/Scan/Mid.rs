//! # Format::Rule::Blank::Rust::Mid: The string and comment state a line leaves open.
//!
//! ## Contract
//!
//! - `Struct`: The string and comment state a line leaves open.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Blank::Rust`; the parent module owns the shared
//!   contract.

/// The string and comment state a line leaves open.
#[derive(Debug, Clone, Copy, Default)]
pub struct Struct {

	/// Whether the line starts or ends inside a `/* */` comment.
	pub(in crate::Format::Rule::Blank::Rust) Block:bool,

	/// The number of `#` in an open raw string, or none.
	pub(in crate::Format::Rule::Blank::Rust) Raw:Option<usize>,

	/// Whether the line starts or ends inside a double-quoted string.
	pub(in crate::Format::Rule::Blank::Rust) Double:bool,
}
