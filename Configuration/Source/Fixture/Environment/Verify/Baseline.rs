//! # Fixture::Environment::Verify::Baseline: The fixture render is deterministic and its provenance resolves.
//!
//! ## Contract
//!
//! - `Fn`: The fixture render is deterministic and its provenance resolves.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Verify`; the parent module owns the
//!   shared contract.

/// The fixture render is deterministic and its provenance resolves.
pub fn Fn(StorePath:&Path, SourceRoot:&Path) -> Result<(), String> {

	if !StorePath.exists() {
		return Ok(());
	}

	let First = crate::Fixture::Environment::Verify::Fixture::Fn(StorePath);

	if First != crate::Fixture::Environment::Verify::Fixture::Fn(StorePath) {
		return Err(String::from("fixture render is not deterministic"));
	}

	if First.is_empty() {
		return Err(String::from("the store fixture is empty"));
	}

	let Channels = M!((Store::Contract::Channel::Read(StorePath)) |> Context("channels read"))?;

	if Channels.is_empty() {
		return Err(String::from("channels are not ingested"));
	}

	for Each in &Channels {
		if !crate::Fixture::Environment::Verify::Resolves::Fn(
			SourceRoot,

			&Each.Module,

			Each.Line,
		) {
			return Err(format!(
				"channel {} provenance does not resolve: {}:{:?}",

				Each.ID, Each.Module, Each.Line
			));
		}
	}

	let Services = M!((Store::Contract::Service::Read(StorePath)) |> Context("services read"))?;

	if Services.is_empty() {
		return Err(String::from("services are not ingested"));
	}

	for Each in &Services {
		if !crate::Fixture::Environment::Verify::Resolves::Fn(
			SourceRoot,

			&Each.Module,

			Each.Line,
		) {
			return Err(format!(
				"service {} provenance does not resolve: {}:{:?}",

				Each.ID, Each.Module, Each.Line
			));
		}
	}

	Ok(())
}

use std::path::Path;
