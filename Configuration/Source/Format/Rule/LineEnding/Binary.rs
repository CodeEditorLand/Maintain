//! # Format::Rule::LineEnding::Binary: Whether the bytes are a file this pass will not read as text.
//!
//! ## Contract
//!
//! - `Fn`: Whether the bytes are a file this pass will not read as text.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::LineEnding`; the parent module owns the shared
//!   contract.

/// Whether the bytes are a file this pass will not read as text.
pub fn Fn(Bytes:&[u8]) -> bool {

	let Head =
		&Bytes[..Bytes.len().min(crate::Format::Rule::LineEnding::Span::Const)];

	Head.contains(&0)
}
