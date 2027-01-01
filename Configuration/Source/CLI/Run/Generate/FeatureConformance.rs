//! # CLI::Run::Generate::FeatureConformance: derive, emit or check the conformance matrix
//!
//! ## Contract
//!
//! - `Fn(Check, AcceptBaseline) -> Type<()>`: the `FeatureConformance` verb
//!   over the catalog row `Maintain.FeatureConformance`:
//!   - default: derives and emits `.config/land/generated/feature-conformance/
//!     {Report.md,Certificate.json}` write-if-changed through
//!     `Catalog::Emit_One` on a plain machine (the derivation reads no Rest
//!     facts and the matrix is a typed view over the canonical FeatureCore
//!     graph); never touches the behavior-loss baseline.
//!   - `--Check`: runs `FeatureConformance::Gate::Check` (fresh derivation,
//!     every invariant, zero error findings, baseline regressions and byte
//!     comparison of the two artifacts); writes nothing and refuses stale or
//!     missing artifacts with the exact regeneration command.
//!   - `--AcceptBaseline`: the only baseline writer. Derives the fresh matrix,
//!     writes the baseline through `FeatureConformance::Baseline::Write`
//!     (atomic), then emits the artifacts; prints the accepted baseline path.
//! - `MUST` keep reading, classification and rendering in
//!   `FeatureConformance::{Facts,Compute,Render}`; this handler only maps the
//!   verb onto the catalog row, gate and baseline writer.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; `Maintain Derivations Emit|Check --Only
//!   Maintain.FeatureConformance` reaches the same catalog row.
//! - `--AcceptBaseline` is an explicit, deliberate acceptance of the current
//!   matrix as the new ratchet; never called by `Machine::Emit`.

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;

/// Derive, emit or check the feature x strategy x flavor conformance matrix.
pub fn Fn(Check: bool, AcceptBaseline: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Machine = Hosted::Derivation::Machine::New();

	let ID = <crate::FeatureConformance::Derive::Domain as Hosted::Derivation::Domain>::ID;

	let Missing = || {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"derivation `{ID}` is not registered"
		))
	};

	if AcceptBaseline {
		let Outcome = Machine
			.Derive::<crate::FeatureConformance::Derive::Domain>(
				&crate::FeatureConformance::Derive::Input::New(&LandRoot),
			)
			.map_err(|Why| {
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					Why.to_string(),
				)
			})?;

		let Baseline = crate::FeatureConformance::Baseline::Write(
			&LandRoot,
			&Outcome.Value,
		)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		let Emitted =
			crate::Derivation::Catalog::Emit_One(ID, &Machine, &LandRoot)
				.ok_or_else(Missing)?
				.map_err(|Why| {
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
						Why.to_string(),
					)
				})?;

		let Changed = Emitted.iter().filter(|Each| Each.Changed).count();

		println!(
			"feature conformance: baseline accepted at {} (digest {}), {Changed} artifact(s) changed",
			crate::FeatureConformance::Contract::BaselinePath,
			Baseline.Digest
		);

		return Ok(());
	}

	if Check {
		crate::FeatureConformance::Gate::Check(&LandRoot)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		println!("feature conformance: current");

		return Ok(());
	}

	let Emitted = crate::Derivation::Catalog::Emit_One(ID, &Machine, &LandRoot)
		.ok_or_else(Missing)?
		.map_err(|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
				Why.to_string(),
			)
		})?;

	let Changed = Emitted.iter().filter(|Each| Each.Changed).count();

	println!("feature conformance: {Changed} artifact(s) changed");

	Ok(())
}
