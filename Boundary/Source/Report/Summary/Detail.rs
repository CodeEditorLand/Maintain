//! # Boundary::Report::Summary::Detail: one-line Maintain boundary counts
//!
//! ## Contract
//!
//! - `Fn(&Struct) -> String`: deterministic one-line detail with every count.
//!
//! ## Limits
//!
//! - Formats the report only; does not rescan.

impl ReportSummaryRow {

	/// Deterministic one-line detail with every count.
	pub fn Detail(&self) -> String {
		format!(
			"plane {} owner {}; files {} scanned; forbidden refs {} files {} deps {}; facades {}",

			Plane::Const,

			Owner::Const,

			self.Files_Scanned,

			self.Forbidden_Refs.len(),

			self.Research_Files.len(),

			self.Forbidden_Deps.len(),

			self.Facades.len(),
		)
	}
}

use super::ReportSummaryRow;

use crate::Contract::{Owner, Plane};
