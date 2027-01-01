//! # Boundary::Elements::ElementSummary::Detail: one-line Element counts
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String`: deterministic one-line detail.
//!
//! ## Limits
//!
//! - Formats the summary only; does not rescan.

impl ElementsElementSummary {

	/// Deterministic one-line detail.
	pub fn Detail(&self) -> String {
		format!(
			"{}: declared {}; forbidden refs {} files {} deps {} packages {}; facades {}",

			self.Name,

			self.Declared,

			self.Forbidden_Refs.len(),

			self.Forbidden_Files.len(),

			self.Forbidden_Deps.len(),

			self.Forbidden_Packages.len(),

			self.Facades.len(),
		)
	}
}

use super::ElementsElementSummary;
