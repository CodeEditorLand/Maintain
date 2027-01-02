//! # LanguageAssociations::Gate: freshness and invariant gate
//!
//! ## Contract
//!
//! - `Check(<LandRoot>) -> Result<(), String>`: derives the tables fresh
//!   through a plain read-only machine, verifies the computed
//!   schema/digest/count/ table/sort invariants, then hands one
//!   `Hosted::Derivation::Drift::Declaration::Struct` to the shared drift engine: the
//!   generated artifacts, owned output scope, derivation error findings and the
//!   certificate check through `Hosted::Provenance::Emit` are verified in one
//!   place. The same drift verification applies the shared
//!   `Provenance::Digest::Certificate::Resolve_Certificate_Row::Fn` resolver to the store-backed
//!   certificate inputs.
//! - `Validate(<LandRoot>) -> Result<Output, String>`: derives and checks the
//!   invariants without comparing committed files.
//!
//! ## Limits
//!
//! - Reads only; never writes generated files.
//! - Note findings (association/alias collisions) are advisory and do not fail
//!   the gate; only `Error` findings do.

use std::path::Path;

use ::LanguageAssociations::Model::Output;

use super::{
	Derive::{Domain, Input},
	Render,
};

fn Invariants(Output: &Output) -> Result<(), String> {
	for Each in Render::Invariants(Output) {
		if !Each.Ok {
			return Err(format!(
				"language-association invariant {} failed: {}",
				Each.ID, Each.Detail
			));
		}
	}

	Ok(())
}

/// Check that the committed language-association artifacts are fresh and valid.
pub fn Check(Root: &Path) -> Result<(), String> {
	// Gate checks are read-only: construct a plain machine so no facts prelude
	// can auto-regenerate inputs. The CLI handler verifies/refreshes facts
	// before calling this gate.
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<Domain>(&Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	Invariants(&Outcome.Value)?;

	let Input = Input::New(Root);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		Render::Language_Associations_Generator,
		Render::Language_Associations_Version,
		Render::Language_Associations_Domain_ID,
		Render::Language_Associations_Regen,
	);

	crate::Validate::Certificate::Verify_With(
		&Hosted::Derivation::Drift::Declaration::Struct::New(Root, &Generator)
			.With_Label("language-association artifact")
			.With_Outputs(Render::Artifacts(&Input, &Outcome.Value))
			.With_Scopes(&[
				"Element/Mountain/Configuration/Generated/Fact/LanguageAssociations*",
				"Element/Air/Configuration/Generated/ContributionLanguage*",
			])
			.With_Findings(&Outcome.Findings)
			.With_Certificate(Render::Language_Associations_Certificate_Path)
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
