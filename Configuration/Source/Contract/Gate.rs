//! # Contract::Gate: freshness and invariant gate for the cross-language contracts
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`: derives fresh through a plain
//!   read-only machine, verifies the computed invariants, rejects error
//!   findings and byte-compares the generated TypeScript module, generated Rust
//!   module and certificate with their committed files. Refuses stale or
//!   missing artifacts with a message naming the path and the regeneration
//!   command.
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
				"contract invariant {} failed: {}",
				Each.ID, Each.Detail
			));
		}
	}

	Ok(())
}

/// Check that the committed cross-language contract artifacts are fresh and
/// valid.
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
				"contract finding {}: {}",
				Each.Code, Each.Message
			));
		}
	}

	let Input = Input::New(Root);

	for Artifact in Render::Artifacts(&Input, &Outcome.Value) {
		let Existing = std::fs::read(&Artifact.Path).map_err(|Why| {
			format!(
				"contract artifact {} is missing ({Why}); run `Maintain Contract` or `Hosted::Derivation::Machine::Emit::<Contract::Derive::Domain>`",
				Artifact.Path.display()
			)
		})?;

		if Existing.as_slice() != Artifact.Text.as_bytes() {
			return Err(format!(
				"contract artifact {} is stale ({} committed bytes, {} fresh bytes); run `Maintain Contract` or `Hosted::Derivation::Machine::Emit::<Contract::Derive::Domain>`",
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
