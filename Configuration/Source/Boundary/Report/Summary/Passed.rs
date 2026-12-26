//! # Boundary::Report::Summary::Passed: is the Maintain boundary green?
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> bool`: whether every Maintain boundary condition holds.
//!
//! ## Limits
//!
//! - Reads the report only; does not rescan.

impl Struct {

	/// Whether every Maintain boundary condition holds.
	pub fn Passed(&self) -> bool {
		self.Forbidden_Refs.is_empty()

			&& self.Research_Files.is_empty()

			&& self.Forbidden_Deps.is_empty()

			&& self.Facades.is_empty()
	}
}

use super::Struct;
