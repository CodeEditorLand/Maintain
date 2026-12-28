//! # Format::Outcome::Unchanged: The record of a pass that found nothing to change.
//!
//! ## Contract
//!
//! - `Method`: The record of a pass that found nothing to change.
//!
//! ## Limits
//!
//! - One leaf of `Format::Outcome`; the parent module owns the shared contract.

impl Struct {

	/// The record of a pass that found nothing to change.
	pub fn Unchanged(Target:&crate::Format::Target::Struct) -> Self {
		Self {
			Changed:false,

			Kind:Target.Kind,

			Path:Target.Path.clone(),

			Skipped:false,
		}
	}
}

use super::Struct;
