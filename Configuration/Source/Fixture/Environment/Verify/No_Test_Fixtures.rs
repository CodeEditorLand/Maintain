//! # Fixture::Environment::Verify::No_Test_Fixtures: No ingested row comes from a test fixture path.
//!
//! ## Contract
//!
//! - `Fn`: No ingested row comes from a test fixture path.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Verify`; the parent module owns the
//!   shared contract.

/// No ingested row comes from a test fixture path.
pub fn Fn(StorePath:&Path) -> Result<(), String> {

	if !StorePath.exists() {
		return Ok(());
	}

	for Each in M!((Store::Contract::Channel::Read(StorePath)) |> Context("channels read"))?
	{
		if crate::Fixture::Environment::Verify::Is_Test::Fn(&Each.Module) {
			return Err(format!(
				"channel {} is from a test path: {}",

				Each.ID, Each.Module
			));
		}
	}

	for Each in M!((Store::Contract::Service::Read(StorePath)) |> Context("services read"))?
	{
		if crate::Fixture::Environment::Verify::Is_Test::Fn(&Each.Module) {
			return Err(format!(
				"service {} is from a test path: {}",

				Each.ID, Each.Module
			));
		}
	}

	Ok(())
}

use std::path::Path;
