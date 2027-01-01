//! # Format::Exclusion::Prune: whether the walk prunes a directory name at any depth
//!
//! ## Contract
//!
//! - `Fn(Name) -> bool`: whether any `Source::Rules()` row lists `Name` in `Prune`.
//!
//! ## Limits
//!
//! - One predicate over the one descriptor; it owns no name list.

/// Whether the walk prunes `Name` at any depth.
pub fn Fn(Name:&str) -> bool {

	super::Source::Rules()
		.iter()
		.any(|Each| Each.Prune.contains(&Name))
}
