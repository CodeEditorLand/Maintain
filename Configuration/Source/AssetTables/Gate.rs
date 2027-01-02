//! # AssetTables::Gate: freshness and invariant gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`: derives the tables fresh
//!   through a plain read-only machine, verifies the computed
//!   schema/digest/count/table invariants, then hands one
//!   `Hosted::Derivation::Drift::Declaration::Struct` to the shared drift engine: the
//!   generated artifacts (Rust table, TypeScript table and certificate), owned
//!   output scopes, derivation error findings and the certificate check through
//!   `Hosted::Provenance::Emit` are verified in one place. The certificate
//!   inputs are resolved through the shared
//!   `Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn` resolver so store-backed
//!   sections verify against their typed rows.
//! - `Validate(<LandRoot>) -> Result<Output, String>`: derives and checks the
//!   invariants without comparing committed files.
//!
//! ## Limits
//!
//! - Reads only; never writes generated files.
//! - Note findings (a theme extension without a readable label table) are
//!   advisory and do not fail the gate; only `Error` findings do.

use std::path::Path;

use ::AssetTables::Model::Output;

use super::{
	Derive::{Domain, Input},
	Render,
};

fn Invariants(Output: &Output) -> Result<(), String> {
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
pub fn Check(Root: &Path) -> Result<(), String> {
	// Gate checks are read-only: construct a plain machine so no facts prelude
	// can auto-regenerate inputs. The CLI handler verifies/refreshes facts
	// before calling this gate.
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	let Input = Input::New(Root);

	let Generator = Render::Generator();

	crate::Validate::Certificate::Verify_With(
		&Hosted::Derivation::Drift::Declaration::Struct::New(Root, &Generator)
			.With_Label("asset-table artifact")
			.With_Outputs(Render::Artifacts(&Input, &Outcome.Value))
			.With_Scopes(&[
				"Element/Mountain/Configuration/Generated/Asset",
				"Element/Sky/Source/Generated/Asset",
			])
			.With_Findings(&Outcome.Findings)
			.With_Certificate(Render::Asset_Tables_Certificate_Path)
			.With_Fresh_Certificate(Outcome.Certificate.clone()),
		::Generator::Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn(
			&Outcome.Certificate,
			Root,
		),
	)
	.Into_Result()
}

/// Derive and check the invariants without comparing committed files.
pub fn Validate(Root: &Path) -> Result<Output, String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	Ok(Outcome.Value)
}
