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
pub(crate) fn Fn(Key:&str) -> Result<String> {

	match env::var(Key) {
		Ok(It) => Ok(It),

		Err(_) => Err(format!("{} is not set", Key)),
	}
}

use std::env;

use crate::Contract::Result::Type as Result;
