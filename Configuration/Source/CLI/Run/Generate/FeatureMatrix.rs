//! # CLI::Run::Generate::FeatureMatrix: derive, emit or check the feature matrix
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `FeatureMatrix` verb over the catalog row
//!   `Maintain::FeatureMatrix` on `Catalog::Shared_Machine()`:
//!   - default: `Catalog::Emit_One` derives the thin view and writes
//!     `.config/land/generated/feature-matrix/Certificate.json` only when bytes
//!     differ, printing the changed-artifact count (the view is typed in memory
//!     over the canonical FeatureCore graph);
//!   - `--Check`: `Catalog::Check_One` recomputes in memory and compares every
//!     rendered artifact with the committed file; writes nothing and refuses
//!     with the stale/missing paths when any differs.
//! - `MUST` keep all parsing/joining/rendering in `FeatureMatrix::Derive` and
//!   the engine, and input construction/artifact projection in
//!   `Derivation::Catalog`; this handler only maps the verb onto the row.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the derivation lives in
//!   `crate::FeatureMatrix::Derive` and the catalog row is the single handler
//!   seam (the generic `Maintain Derivations Emit|Check --Only
//!   Maintain::FeatureMatrix` reaches the same row).
//! - Exit status is 1 on a stale `--Check` (via `Enum::Refused`).

/// Derive, emit or check the feature matrix artifacts.
pub fn Fn(Check: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	match Check {
		true => ::Facts::Ensure::Check(&LandRoot),

		false => ::Facts::Ensure::Auto(&LandRoot),
	}
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let ID = <crate::FeatureMatrix::Derive::Domain as Hosted::Derivation::Domain>::ID;

	let Missing = || {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"derivation `{ID}` is not registered"
		))
	};

	if Check {
		// Keep the shared machine's facts prelude read-only for the whole
		// check, not just the explicit ensure above: a fact change between
		// the two must refuse instead of auto-regenerating during `--Check`.
		let _Read_Only = ::Facts::Read_Only::Enter();

		let Stale =
			crate::Derivation::Catalog::Check_One(ID, Machine, &LandRoot)
				.ok_or_else(Missing)?
				.map_err(|Why| {
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
						Why.to_string(),
					)
				})?;

		if !Stale.is_empty() {
			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					format!(
						"feature matrix artifacts are stale: {}",
						Stale.join("; ")
					),
				),
			);
		}

		println!("feature matrix: current");

		return Ok(());
	}

	let Emitted = crate::Derivation::Catalog::Emit_One(ID, Machine, &LandRoot)
		.ok_or_else(Missing)?
		.map_err(|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
				Why.to_string(),
			)
		})?;

	let Changed = Emitted.iter().filter(|Each| Each.Changed).count();

	println!("feature matrix: {Changed} artifact(s) changed");

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
