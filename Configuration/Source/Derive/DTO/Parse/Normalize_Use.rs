//! # Derive::DTO::Parse::Normalize_Use: Resolve a `use` path prefix to normalized segments.
//!
//! ## Contract
//!
//! - `Fn`: Resolve a `use` path prefix to normalized segments.
//!
//! ## Limits
//!
//! - One leaf of `Derive::DTO::Parse`; the parent module owns the shared
//!   contract.

/// Resolve a `use` path prefix to normalized segments.
pub(crate) fn Fn(Prefix:&[String], Module:&[String]) -> Vec<String> {

	if Prefix.is_empty() {
		return Vec::new();
	}

	if Prefix[0] == "crate" {
		return Prefix[1..].to_vec();
	}

	if Prefix[0] == "self" {
		let mut Out = Module.to_vec();

		Out.extend(Prefix[1..].iter().cloned());

		return Out;
	}

	if Prefix[0] == "super" {
		let mut Depth = 0usize;

		while Depth < Prefix.len() && Prefix[Depth] == "super" {
			Depth += 1;
		}

		let mut Out = Module[..Module.len().saturating_sub(Depth)].to_vec();

		Out.extend(Prefix[Depth..].iter().cloned());

		return Out;
	}

	Prefix.to_vec()
}
