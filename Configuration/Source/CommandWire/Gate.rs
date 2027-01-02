//! # CommandWire::Gate: freshness and invariant gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`: derives the tables fresh
//!   through a plain read-only machine, verifies the computed invariants, then
//!   hands one `Hosted::Derivation::Drift::Declaration::Struct` to the shared drift
//!   engine: the generated artifacts (Rust module and certificate), owned
//!   output scope, derivation error findings and the certificate check through
//!   `Hosted::Provenance::Emit` are verified in one place. The shared
//!   `Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn` resolver handles
//!   generator-owned certificate input rows.
//! - `Check` also refuses generated-vs-authored row-count drift: the committed
//!   module's declared `COUNT` values must equal the derived table row counts
//!   (stale domain output with extra rows fails the gate instead of
//!   persisting).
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

fn Invariants(Output: &Output) -> Result<(), String> {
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
pub fn Check(Root: &Path) -> Result<(), String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	let Committed_Path = Root.join(Render::Rust_Path);

	if Committed_Path.is_file() {
		let Committed = Hosted::Scan::File::Text(&Committed_Path)
			.map_err(|Why| format!("{}: {Why}", Committed_Path.display()))?;

		Render::Drift(&Outcome.Value, &Committed)?;
	}

	let Input = Input::New(Root);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		Render::Generator,
		Render::Domain_Version,
		Render::Domain_ID,
		Render::Regen,
	);

	crate::Validate::Certificate::Verify_With(
		&Hosted::Derivation::Drift::Declaration::Struct::New(Root, &Generator)
			.With_Label("command-wire artifact")
			.With_Outputs(Render::Artifacts(&Input, &Outcome.Value))
			.With_Scopes(&[
				"Element/Mountain/Configuration/Generated/IPC/CommandWire*",
			])
			.With_Findings(&Outcome.Findings)
			.With_Certificate(Render::Certificate_Path)
			.With_Fresh_Certificate(Outcome.Certificate.clone()),
		::Generator::Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn(
			&Outcome.Certificate,
			Root,
		),
	)
	.Into_Result()
}

/// Derive and check the invariants without comparing committed files.
///
/// # Errors
///
/// Returns a message when the derivation refuses or an invariant fails.
pub fn Validate(Root: &Path) -> Result<Output, String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	Ok(Outcome.Value)
}
