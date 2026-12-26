//! # Fixture::Environment::Verify::Digests_Match: Every recorded source digest equals the module file's SHA-256.
//!
//! ## Contract
//!
//! - `Fn`: Every recorded source digest equals the module file's SHA-256.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Verify`; the parent module owns the
//!   shared contract.

/// Every recorded source digest equals the module file's SHA-256.
pub fn Fn(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {

	if !StorePath.exists() {
		return Ok(());
	}

	for Each in Store::Contract::Channel::Read(StorePath)
		.map_err(|Each| format!("channels read: {Each}"))?
	{
		let Some(Digest) = &Each.SourceSHA256 else {
			continue;
		};

		if crate::Fixture::Environment::Verify::SHA::Fn(
			&std::fs::read(SourceRoot.join(&Each.Module)).map_err(|Error| {
				format!("channel {} module read: {Error}", Each.ID)
			})?,
		) != *Digest
		{
			return Err(format!(
				"channel {} source digest does not match the file",

				Each.ID
			));
		}
	}

	Ok(())
}

use std::path::Path;

use sha2::{Digest, Sha256};
