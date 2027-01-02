//! # Derivation::Catalog::Test::Capture_Guard: install and restore the global stage sink
//!
//! ## Contract
//!
//! - `Struct::Install` installs the capturing sink and restores the previous sink on drop.
//!
//! ## Limits
//!
//! - Test-only RAII guard.

pub(super) struct Struct {
	pub(super) Previous: Option<Hosted::Stage::Sink>,
}

impl Struct {
	pub(super) fn Install() -> Self {
		let Previous = Hosted::Stage::Current_Sink();

		Hosted::Stage::Set_Sink(Some(Capture));

		Struct { Previous }
	}
}

impl Drop for Struct {
	fn drop(&mut self) { Hosted::Stage::Set_Sink(self.Previous); }
}

use super::Capture::Fn as Capture;
