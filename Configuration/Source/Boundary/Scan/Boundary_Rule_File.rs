//! # Boundary::Scan::Boundary_Rule_File: whether a relative path belongs to a Boundary rule owner
//!
//! ## Contract
//!
//! - `Fn(Relative) -> bool`: whether a `/`-separated relative path is a
//!   `Boundary.rs` rule file or lies under a `Boundary` directory.
//!
//! ## Limits
//!
//! - Path-shape check only; reads no file.

/// Whether a `/`-separated relative path belongs to a Boundary rule owner.
pub(in crate::Boundary) fn Fn(Relative:&str) -> bool {
	Relative
		.split('/')
		.any(|Each| Each == "Boundary" || Each == "Boundary.rs")
}
