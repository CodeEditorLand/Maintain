//! # Manifest::Cargo::Scan::Value: The version a declaration's value names, and whether it is pinned.
//!
//! ## Contract
//!
//! - `Fn`: The version a declaration's value names, and whether it is pinned.
//!
//! ## Limits
//!
//! - One leaf of `Manifest::Cargo::Scan`; the parent module owns the shared
//!   contract.

/// The version a declaration's value names, and whether it is pinned.
pub fn Fn(Rest: &str) -> Option<(String, bool)> {
	let Version = match Rest.chars().next() {
		Some(crate::Cargo::Scan::Quote::Const) => {
			crate::Cargo::Scan::Quoted::Fn(Rest)
		},

		Some('{') => crate::Cargo::Scan::Inline::Fn(Rest),

		_ => None,
	};

	let Version = M!(Let_Some(Version, Version, {
		return None;
	}));

	let Exact = Version.starts_with('=');

	Some((Version, Exact))
}
