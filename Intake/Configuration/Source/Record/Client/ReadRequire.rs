//! # Intake::Record::Client::ReadRequire: read and watch a `Require` document
//!
//! ## Contract
//!
//! - `Struct::ReadRequire(Path:&Path) -> Result<String>`: read a `Require`
//!   document and declare it as a build input.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record::Client`; the parent module owns the shared
//!   contract.

impl Struct {

	/// Read a `Require` document and declare it as a build input.
	///
	/// # Errors
	///
	/// Returns `Err` when the watch cannot be emitted, the file cannot be
	/// read, or its length exceeds `RequireLimit`.
	pub fn ReadRequire(Path:&Path) -> Result<String> {
		Compositional::Build::Build::Struct::Emit_Watch(
			&Path.display().to_string(),
		)?;

		let Text = match fs::read_to_string(Path) {
			Ok(It) => It,

			Err(Cause) => {
				return Err(format!(
					"cannot read {}: {}",

					Path.display(),

					Cause
				));
			},
		};

		match Text.len() <= crate::Contract::RequireLimit::Const {
			true => Ok(Text),

			false => {
				Err(format!(
					"{} is {} bytes, above the {} byte budget",

					Path.display(),

					Text.len(),

					crate::Contract::RequireLimit::Const
				))
			},
		}
	}
}

use std::{fs, path::Path};

use crate::Contract::Result::Type as Result;

use super::Struct;
