//! # Format::Integrity::Check::Rust: parse one Rust source and refuse structural damage.
//!
//! ## Contract
//!
//! - `Fn(Label, Text) -> Result<(), String>`: parse Rust through
//!   `syn::parse_file` and refuse a parser error or a suspicious appended
//!   closing-token tail.
//!
//! ## Limits
//!
//! - One leaf of `Format::Integrity::Check`; the parent module owns the shared
//!   contract.

/// Parse one Rust source and refuse structural damage.
///
/// # Errors
///
/// Returns a parser error for truncated, unterminated or unexpected-EOF Rust, or
/// a suspicious appended closing-token tail.
pub fn Fn(Label: &str, Text: &str) -> Result<(), String> {
	let _ = syn::parse_file(Text).map_err(|Why| {
		format!("{Label}: Rust does not parse: {Why}")
	})?;

	crate::Integrity::Tail::Fn(Text).map_err(|Why| format!("{Label}: {Why}"))
}
