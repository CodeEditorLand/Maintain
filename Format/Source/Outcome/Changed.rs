//! # Format::Outcome::Changed: The record of a pass that rewrote the file.
//!
//! ## Contract
//!
//! - `Method`: The record of a pass that rewrote the file.
//!
//! ## Limits
//!
//! - One leaf of `Format::Outcome`; the parent module owns the shared contract.

impl FormatOutcomeRow {
	/// The record of a pass that rewrote the file.
	pub fn Changed(Target: &crate::Target::Struct) -> Self {
		Self {
			Changed: true,

			Kind: Target.Kind,

			Path: Target.Path.clone(),

			Skipped: false,
		}
	}
}

use super::FormatOutcomeRow;
