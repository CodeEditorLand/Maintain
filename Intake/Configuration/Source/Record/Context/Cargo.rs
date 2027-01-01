//! # Intake::Record::Context::Cargo: the context Cargo is building in
//!
//! ## Contract
//!
//! - `Struct::Cargo() -> Result<Struct>`: the context Cargo is currently
//!   building in.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record::Context`; the parent module owns the shared
//!   contract.

impl RecordContextRow {
	/// The context Cargo is currently building in.
	///
	/// # Errors
	///
	/// Returns `Err` when a required Cargo environment variable is absent.
	pub fn Cargo() -> Result<Self> {
		let mut Features: Vec<String> = Hosted::Environment::Read::Vars()
			.into_iter()
			.map(|(Key, _)| Key)
			.filter(|Key| Key.starts_with("CARGO_FEATURE_"))
			.collect();

		Features.sort();

		Ok(Self {
			Element: crate::File::Read::Fn("CARGO_PKG_NAME")?,

			Features,

			Host: crate::File::Read::Fn("HOST")?,

			Profile: crate::File::Read::Fn("PROFILE")?,

			Target: crate::File::Read::Fn("TARGET")?,
		})
	}
}

use crate::Contract::Result::ContractResultType as Result;
use super::RecordContextRow;
