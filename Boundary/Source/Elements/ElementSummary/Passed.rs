//! # Boundary::Elements::ElementSummary::Passed: is the Element boundary green?
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> bool`: whether the Element declares its plane and carries
//!   no forbidden artifacts (including cross-plane facades).
//!
//! ## Limits
//!
//! - Reads the summary only; does not rescan.

impl ElementsElementSummary {

	/// Whether the Element declares its plane and carries no forbidden
	/// artifacts (including cross-plane facades).
	pub fn Passed(&self) -> bool {
		self.Declared
			&& self.Forbidden_Refs.is_empty()

			&& self.Forbidden_Files.is_empty()

			&& self.Forbidden_Deps.is_empty()

			&& self.Forbidden_Packages.is_empty()

			&& self.Facades.is_empty()
	}
}

use super::ElementsElementSummary;
