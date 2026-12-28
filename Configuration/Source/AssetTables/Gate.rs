//! # AssetTables::Gate: freshness and invariant gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`: derives the tables fresh
//!   through a plain read-only machine, verifies the computed
//!   schema/digest/count/table invariants, rejects error-severity findings,
//!   then byte-compares every generated artifact (Rust table, TypeScript table
//!   and certificate) with its committed file. Refuses stale or missing
//!   artifacts with a message naming the path and the regeneration command.
//! - `Validate(<LandRoot>) -> Result<Output, String>`: derives and checks the
//!   invariants without comparing committed files.
//!
//! ## Limits
//!
//! - Reads only; never writes generated files.
//! - Note findings (a theme extension without a readable label table) are
//!   advisory and do not fail the gate; only `Error` findings do.

use std::path::Path;

use super::{
	Derive::{Domain, Input},
	Model::Output,
	Render,
};

fn Invariants(Output:&Output) -> Result<(), String> {
	for Each in Render::Invariants(Output) {
		if !Each.Ok {
			return Err(format!(
				"asset-table invariant {} failed: {}",
				Each.ID, Each.Detail
			));
		}
	}

	Ok(())
}

/// Check that the committed asset-table artifacts are fresh and valid.
pub fn Check(Root:&Path) -> Result<(), String> {
	// Gate checks are read-only: construct a plain machine so no facts prelude
	// can auto-regenerate inputs. The CLI handler verifies/refreshes facts
	// before calling this gate.
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	for Each in &Outcome.Findings {
		if Each.Severity == Hosted::Derivation::Severity::Error {
			return Err(format!(
				"asset-table finding {}: {}",
				Each.Code, Each.Message
			));
		}
	}

	let Input = Input::New(Root);

	for Artifact in Render::Artifacts(&Input, &Outcome.Value) {
		let Existing = std::fs::read(&Artifact.Path).map_err(|Why| {
			format!(
				"asset-table artifact {} is missing ({Why}); run `Maintain AssetTables` or `Hosted::Derivation::Machine::Emit::<AssetTables::Derive::Domain>`",

				Artifact.Path.display()
			)
		})?;

		if Existing.as_slice() != Artifact.Text.as_bytes() {
			return Err(format!(
				"asset-table artifact {} is stale ({} committed bytes, {} fresh bytes); run `Maintain AssetTables` or `Hosted::Derivation::Machine::Emit::<AssetTables::Derive::Domain>`",
				Artifact.Path.display(),
				Existing.len(),
				Artifact.Text.len()
			));
		}
	}

	Ok(())
}

/// Derive and check the invariants without comparing committed files.
pub fn Validate(Root:&Path) -> Result<Output, String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	Ok(Outcome.Value)
}
