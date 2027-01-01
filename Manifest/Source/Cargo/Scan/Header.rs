//! # Manifest::Cargo::Scan::Header: The section name a `[header]` line declares.
//!
//! ## Contract
//!
//! - `Fn`: The section name a `[header]` line declares.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// The section name a `[header]` line declares.
pub fn Fn(Line:&str) -> Option<String> {

	let Inner = Line.strip_prefix('[')?.strip_suffix(']')?;

	if Inner.is_empty() || Inner.contains('[') || Inner.contains(']') {
		return None;
	}

	Some(Inner.trim().to_string())
}
