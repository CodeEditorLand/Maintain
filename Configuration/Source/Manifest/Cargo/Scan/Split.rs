//! # Manifest::Cargo::Scan::Split: Split a `key = value` line at its first `=`.
//!
//! ## Contract
//!
//! - `Fn`: Split a `key = value` line at its first `=`.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// Split a `key = value` line at its first `=`.
pub fn Fn(Line:&str) -> Option<(&str, &str)> {

	let At = Line.find('=')?;

	let Name = Line[..At].trim_end();

	let Rest = Line[At + 1..].trim_start();

	match crate::Manifest::Cargo::Scan::Key::Fn(Name) {
		true => Some((Name, Rest)),

		false => None,
	}
}
