//! # Boundary::Elements::ElementSummary::Detail: one-line Element counts
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String`: deterministic one-line detail.
//!
//! ## Limits
//!
//! - Formats the summary only; does not rescan.

impl Struct {

	/// Deterministic one-line detail.
	pub fn Detail(&self) -> String {
		format!(
			"{}: declared {}; forbidden refs {} files {} deps {} packages {}; facades {}; manifests {}",

			self.Name,

			self.Declared,

			self.Forbidden_Refs.len(),

			self.Forbidden_Files.len(),

			self.Forbidden_Deps.len(),

			self.Forbidden_Packages.len(),

			self.Facades.len(),

			self.Manifests.len(),
		)
	}
}

use super::Struct;
