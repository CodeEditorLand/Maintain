//! # CLI::Run::Generate::Ownership: derive or check the generated artifact ownership map
//!
//! ## Contract
//!
//! - `Fn(Check, AcceptSizeBaseline) -> Type<()>`: the `Ownership` verb over the
//!   registry row `Maintain.Ownership` on `Catalog::Shared_Machine()`.
//!   - With `--AcceptSizeBaseline`, measures the current inventory through
//!     `Ownership::Size::Collect::Report` and writes the typed ratchet baseline
//!     projection through `Ownership::Size::Baseline::Write`; never combined
//!     with `--Check`.
//!   - With `--Check`, verifies facts read-only (`Facts::Ensure::Check`), then
//!     runs `Ownership::Check::Fn` (collects the map without writing and
//!     reports every unowned artifact, internal JSON, undeclared consumer read,
//!     write-path drift, missing/regressed size budget or invalid allowance);
//!     writes nothing.
//!   - Otherwise refreshes stale facts through `Facts::Ensure::Auto`, runs
//!     `Catalog::Emit_One` (write-if-changed through `Machine::Emit`), and
//!     prints the changed-artifact count.
//! - `MUST` keep all input reading, joining, rendering and checks in
//!   `Ownership::{Collect,Render,Check}`; this handler only maps the verb to
//!   the registry row / gate.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the derivation lives in
//!   `crate::Ownership::Domain::Domain`.
//! - Emit is a write path (artifacts only change when bytes differ).

/// Derive or check the generated artifact ownership map and size budgets.
///
/// # Errors
///
/// Returns a refused error when facts are stale under `--Check`, the derivation
/// refuses, `--Check` is combined with `--AcceptSizeBaseline`, the size budget
/// baseline cannot be measured/written, or the ownership gate reports findings.
pub fn Fn(Check: bool, AcceptSizeBaseline: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let ID = "Maintain.Ownership";

	if AcceptSizeBaseline {
		if Check {
			return Err(
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
					String::from(
						"--AcceptSizeBaseline cannot be combined with --Check",
					),
				),
			);
		}

		let Report = crate::Ownership::Size::Collect::Report(&LandRoot)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		let Baseline =
			crate::Ownership::Size::Baseline::Write(&LandRoot, &Report.Entries)
				.map_err(
					::Generator::Runtime::Error::RuntimeErrorEnum::Refused,
				)?;

		println!(
			"ownership size baseline: {} entries accepted",
			Baseline.Entries.len()
		);

		return Ok(());
	}

	if Check {
		// Read-only check: verify facts, never regenerate inside `--Check`.
		::Facts::Ensure::Check(&LandRoot)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		crate::Ownership::Check::Fn(&LandRoot)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		println!("ownership: current");

		return Ok(());
	}

	// A plain generator run refreshes stale facts through the existing Rest
	// generator before deriving.
	::Facts::Ensure::Auto(&LandRoot)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Emitted = crate::Derivation::Catalog::Emit_One(ID, Machine, &LandRoot)
		.ok_or_else(|| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
				"derivation `{ID}` is not registered"
			))
		})?
		.map_err(|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
				Why.to_string(),
			)
		})?;

	let Changed = Emitted.iter().filter(|Each| Each.Changed).count();

	println!("ownership: {Changed} artifact(s) changed");

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
