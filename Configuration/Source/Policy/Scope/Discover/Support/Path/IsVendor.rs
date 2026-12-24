//! # Policy::Scope::Discover::IsVendor: Whether one path component names the vendored tree.
//!
//! ## Contract
//!
//! - `Fn`: Whether one path component names the vendored tree.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared contract.

use std::path::{Component, Path};

/// Whether one path component names the vendored tree.
pub fn Fn(Part:Component<'_>) -> bool {
	match Part {
		Component::Normal(Word) => Word == "Dependency",

		_ => false,
	}
}
