//! # Intake::File::Absolute: an environment variable naming an absolute path
//!
//! ## Contract
//!
//! - `Fn(Key:&str) -> Result<PathBuf>`: an environment variable that must name
//!   an absolute path.
//!
//! ## Limits
//!
//! - One leaf of `Intake::File`; the parent module owns the shared contract.

/// An environment variable that must name an absolute path.
pub(crate) fn Fn(Key:&str) -> Result<PathBuf> {

	let Path = PathBuf::from(match Hosted::Environment::Read::String(Key) {
		Some(It) => It,

		None => {
			return Err(format!(
				"{} is required; configure development or choose Frozen \
				 explicitly",
				Key
			));
		},
	});

	match Path.is_absolute() {
		true => Ok(Path),

		false => Err(format!("{} must be an absolute path", Key)),
	}
}

use std::path::PathBuf;

use crate::Contract::Result::ContractResultType as Result;
