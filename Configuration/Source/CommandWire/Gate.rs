//! # CommandWire::Gate: freshness and invariant gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`: derives the tables fresh
//!   through a plain read-only machine, verifies the computed invariants,
//!   rejects error-severity findings, then byte-compares every generated
//!   artifact (Rust module and certificate) with its committed file. Refuses
//!   stale or missing artifacts with a message naming the path and the
//!   regeneration command.
//! - `Validate(<LandRoot>) -> Result<Output, String>`: derives and checks the
//!   invariants without comparing committed files.
//!
//! ## Limits
//!
//! - Reads only; never writes generated files.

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
				"command-wire invariant {} failed: {}",
				Each.ID, Each.Detail
			));
		}
	}

	Ok(())
}

/// Check that the committed command-wire artifacts are fresh and valid.
///
/// # Errors
///
/// Returns a message naming the invariant, finding or stale artifact.
pub fn Check(Root:&Path) -> Result<(), String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	for Each in &Outcome.Findings {
		if Each.Severity == Hosted::Derivation::Severity::Error {
			return Err(format!(
				"command-wire finding {}: {}",
				Each.Code, Each.Message
			));
		}
	}

	let Input = Input::New(Root);

	for Artifact in Render::Artifacts(&Input, &Outcome.Value) {
		let Existing = std::fs::read(&Artifact.Path).map_err(|Why| {
			format!(
				"command-wire artifact {} is missing ({Why}); run `Maintain CommandWire` or `Hosted::Derivation::Machine::Emit::<CommandWire::Derive::Domain>`",

				Artifact.Path.display()
			)
		})?;

		if Existing.as_slice() != Artifact.Text.as_bytes() {
			return Err(format!(
				"command-wire artifact {} is stale ({} committed bytes, {} fresh bytes); run `Maintain CommandWire` or `Hosted::Derivation::Machine::Emit::<CommandWire::Derive::Domain>`",
				Artifact.Path.display(),
				Existing.len(),
				Artifact.Text.len()
			));
		}
	}

	Ok(())
}

/// Derive and check the invariants without comparing committed files.
///
/// # Errors
///
/// Returns a message when the derivation refuses or an invariant fails.
pub fn Validate(Root:&Path) -> Result<Output, String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	Ok(Outcome.Value)
}
