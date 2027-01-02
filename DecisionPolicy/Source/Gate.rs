//! # DecisionPolicy::Gate: validation and freshness gate
//!
//! ## Contract
//!
//! - `Check(Root)`: derives the decision policy through the shared machine
//!   (`Derive::Domain`), which runs `Validate_Fn` and records every `Error`
//!   finding (empty reason or provenance, map-key drift, summary drift), then
//!   hands one `Hosted::Derivation::Drift::Declaration::Struct` to the shared drift
//!   engine: the two rendered typed operation-class projections, their owned
//!   output scopes and the derivation error findings are verified in one place
//!   with the exact regeneration command.
//! - Read-only: never writes an artifact or a fact.
//!
//! ## Limits
//!
//! - Wired as `Gate::Derivation::DecisionPolicyCheck` and as the catalog row's
//!   `Gate`; `Maintain DecisionPolicy --Check` and plain `Maintain
//!   DecisionPolicy` call it through the catalog registration owned by
//!   maintain-codegen-unification.

use std::path::Path;

/// Regeneration command named by every stale or missing artifact refusal.
pub const Regen: &str = "cargo run -q -p Maintain -- DecisionPolicy";

/// Run the validation gate and artifact freshness check.
///
/// # Errors
///
/// Returns the joined error findings and stale/missing artifact paths.
pub fn Check(Root: &Path) -> Result<(), String> {
	let Outcome = Hosted::Derivation::Machine::New()
		.Derive::<super::Derive::Domain>(&super::Derive::Input::New(Root))
		.map_err(|Why| Why.to_string())?;

	let Generator = Hosted::Provenance::Emit::Generator::New(
		"Maintain DecisionPolicy",
		super::Model::Version,
		super::Model::Domain,
		Regen,
	);

	let Input = super::Derive::Input::New(Root);

	Hosted::Derivation::Drift::Declaration::Verify::Fn(
		&Hosted::Derivation::Drift::Declaration::Struct::New(Root, &Generator)
			.With_Label("decision policy artifact")
			.With_Outputs(super::Render::Artifacts(&Input, &Outcome.Value))
			.With_Scopes(&[
				"Element/Mountain/Configuration/Generated/DecisionPolicy",
				"Element/Common/TypeScript/Generated/DecisionPolicy",
			])
			.With_Findings(&Outcome.Findings),
	)
	.Into_Result()
}
