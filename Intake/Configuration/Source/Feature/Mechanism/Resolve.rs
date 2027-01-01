//! # Feature::Mechanism::Resolve: the transitive mechanism closure
//!
//! ## Contract
//!
//! - `Fn(Required:&[&str]) -> Result<Vec<String>, String>`: the mechanisms a
//!   request needs, transitively, sorted and deduplicated.
//!
//! ## Limits
//!
//! - One leaf of `Feature::Mechanism`; the parent module owns the shared
//!   contract.

/// The mechanisms a request needs, transitively, sorted and deduplicated.
///
/// # Errors
///
/// Returns `Err` when the request is empty or names an unknown mechanism, or
/// when the closure exceeds depth 32.
pub fn Fn(Required: &[&str]) -> Result<Vec<String>, String> {
	match Required.is_empty() {
		true => {
			return Err("a feature request names at least one mechanism".into());
		},

		false => {},
	}

	let mut Out: Vec<String> = Vec::new();

	for Each in Required {
		super::Closure::Fn(Each, &mut Out, 0)?;
	}

	Out.sort();

	Out.dedup();

	Ok(Out)
}
