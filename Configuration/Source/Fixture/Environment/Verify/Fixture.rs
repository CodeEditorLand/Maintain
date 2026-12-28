//! # Fixture::Environment::Verify::Fixture: Render the fixture text from the store ingestion rows.
//!
//! ## Contract
//!
//! - `Fn`: Render the fixture text from the store ingestion rows.
//!
//! ## Limits
//!
//! - One leaf of `Fixture::Environment::Verify`; the parent module owns the
//!   shared contract.

/// Render the fixture text from the store ingestion rows.
pub fn Fn(StorePath:&Path) -> String {

	let mut Lines:Vec<String> = Vec::new();

	for Each in Store::Contract::Channel::Read(StorePath).unwrap_or_default() {
		Lines.push(format!(
			"channel|{}|{}|{:?}|{:?}|{}",

			Each.ID, Each.Module, Each.Line, Each.SourceSHA256, Each.Side
		));
	}

	for Each in Store::Contract::Service::Read(StorePath).unwrap_or_default() {
		Lines.push(format!(
			"service|{}|{}|{}|{:?}|{:?}|{}",

			Each.ID,

			Each.Symbol,

			Each.Module,

			Each.Line,

			Each.SourceSHA256,

			Each.Side
		));
	}

	Lines.sort();

	Lines.join("\n")
}

use std::path::Path;
