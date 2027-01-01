//! # CLI::Run::Generate::CommandWire: derive or check the typed command-wire module
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `CommandWire` verb over the catalog row
//!   `Maintain.CommandWire` on `Catalog::Shared_Machine()`.
//!   - With `--Check`, verifies facts read-only (`Facts::Ensure::Check`), then
//!     runs `CommandWire::Gate::Check` (fresh derivation, computed invariants
//!     and byte comparison of the generated Rust module and certificate);
//!     writes nothing and refuses stale artifacts with the regeneration
//!     command.
//!   - Otherwise refreshes stale facts through `Facts::Ensure::Auto`, runs
//!     `Catalog::Emit_One` (write-if-changed through `Machine::Emit`), and
//!     prints the changed-artifact count.
//! - `MUST` keep all input reading, joining and rendering in
//!   `CommandWire::{Facts,Compute,Render}`; this handler only maps the verb to
//!   the catalog row / gate.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the derivation lives in
//!   `crate::CommandWire::Derive`.
//! - Emit is a write path (artifacts only change when bytes differ).

/// Derive or check the generated typed command-wire module.
///
/// # Errors
///
/// Returns a refused error when facts are stale under `--Check`, the derivation
/// refuses, or a committed artifact is stale/missing.
pub fn Fn(Check: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let ID =
		<crate::CommandWire::Derive::Domain as Hosted::Derivation::Domain>::ID;

	if Check {
		// Read-only check: verify facts, never regenerate inside `--Check`.
		::Facts::Ensure::Check(&LandRoot)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		crate::CommandWire::Gate::Check(&LandRoot)
			.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

		println!("command wire: current");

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

	println!("command wire: {Changed} artifact(s) changed");

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
