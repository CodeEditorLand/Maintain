//! # Intake::File::Read: an environment variable, refused when absent
//!
//! ## Contract
//!
//! - `Fn(Key:&str) -> Result<String>`: an environment variable, refused when
//!   absent.
//!
//! ## Limits
//!
//! - One leaf of `Intake::File`; the parent module owns the shared contract.

/// An environment variable, refused when absent.
pub(crate) fn Fn(Key: &str) -> Result<String> {
	match Hosted::Environment::Read::String(Key) {
		Some(It) => Ok(It),

		None => Err(format!("{} is not set", Key)),
	}
}

use crate::Contract::Result::ContractResultType as Result;
