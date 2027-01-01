//! # CLI::Run::Generate::FeatureCore: derive, emit or check the unified feature core
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `FeatureCore` verb over the catalog row
//!   `Maintain.FeatureCore` on `Catalog::Shared_Machine()`:
//!   - default: `Catalog::Emit_One` derives the core and writes
//!     `.config/land/generated/feature-core/Certificate.json` plus the
//!     generated runtime table and TypeScript defines only when bytes differ,
//!     publishing the typed graph rows to
//!     `LibraryStore::Derived::FeatureGraph`, and printing the changed-artifact
//!     count;
//!   - `--Check`: `Catalog::Check_One` recomputes in memory and compares every
//!     rendered artifact with the committed file; writes nothing and refuses
//!     with the stale/missing paths when any differs.
//! - `MUST` keep all parsing/joining/rendering in
//!   `FeatureCore::Derive`/`Render` and the engine; this handler only maps the
//!   verb onto the catalog row.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the generic `Maintain Derivations
//!   Emit|Check --Only Maintain.FeatureCore` reaches the same row.
//! - Exit status is 1 on a stale `--Check` (via `Enum::Refused`).

/// Derive, emit or check the unified feature core artifacts.
pub fn Fn(Check: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	match Check {
		true => ::Facts::Ensure::Check(&LandRoot),

		false => ::Facts::Ensure::Auto(&LandRoot),
	}
	.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let ID =
		<crate::FeatureCore::Derive::Domain as Hosted::Derivation::Domain>::ID;

	let Missing = || {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"derivation `{ID}` is not registered"
		))
	};

	if Check {
		// Keep the shared machine's facts prelude read-only for the whole
		// check, not just the explicit ensure above: a fact change between the
		// two must refuse instead of auto-regenerating during `--Check`.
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
						"feature core artifacts are stale: {}",
						Stale.join("; ")
					),
				),
			);
		}

		println!("feature core: current");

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

	println!("feature core: {Changed} artifact(s) changed");

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
