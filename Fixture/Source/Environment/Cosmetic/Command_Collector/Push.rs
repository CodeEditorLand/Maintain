//! # Fixture::Environment::Cosmetic::Command_Collector::Push: Record one command row at the 1-based line of `Start`.
//!
//! ## Contract
//!
//! - `Method`: Record one command row at the 1-based line of `Start`.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Cosmetic::Command_Collector`; the
//!   parent module owns the shared contract.

impl<'a> CosmeticCommand_Collector<'a> {

	/// Record one command row at the 1-based line of `Start`.
	pub(super) fn Push(&mut self, ID:&str, Start:u32) {
		let At = (Start as usize).min(self.Text.len());

		let Line = self.Text[..At].bytes().filter(|Each| *Each == b'\n').count()

			as u32
			+ 1;

		self.Rows.push((ID.to_string(), Some(Line)));
	}
}

use super::CosmeticCommand_Collector;
