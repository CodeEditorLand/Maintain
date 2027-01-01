//! # Format::Outcome::Skipped: The record of a pass that left a file alone.
//!
//! ## Contract
//!
//! - `Method`: The record of a pass that left a file alone.
//!
//! ## Limits
//!
//! - One leaf of `Format::Outcome`; the parent module owns the shared contract.

impl FormatOutcomeRow {
	/// The record of a pass that left a file alone.
	pub fn Skipped(Target: &crate::Target::Struct) -> Self {
		Self {
			Changed: false,

			Kind: Target.Kind,

			Path: Target.Path.clone(),

			Skipped: true,
		}
	}
}

use super::FormatOutcomeRow;
