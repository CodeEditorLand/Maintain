//! # CLI::Run::Generate::StateAuthority: derive or check the state-authority matrix
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `StateAuthority` verb over the catalog row
//!   `Maintain.StateAuthority` on `Catalog::Shared_Machine()`.
//!   - With `--Check`, verifies facts read-only (`Facts::Ensure::Check`), then
//!     runs `StateAuthority::Check` (fresh derivation and byte comparison of
//!     the generated typed TypeScript matrix); writes nothing and refuses a
//!     stale or missing projection with the regeneration command.
//!   - Otherwise refreshes stale facts through `Facts::Ensure::Auto`, runs
//!     `Catalog::Emit_One` (write-if-changed through `Machine::Emit`, then
//!     publishes the derived rows into `Target/Knowledge.redb` through the
//!     catalog row's `Emit` closure), and prints the changed-artifact count.
//! - `MUST` keep all source reading, derivation and rendering in
//!   `crate::StateAuthority`; this handler only maps the verb to the catalog
//!   row / gate.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the derivation lives in
//!   `crate::StateAuthority::Domain`.
//! - Emit is a write path (artifacts only change when bytes differ).

/// Derive or check the generated state-authority matrix.
pub fn Fn(Check:bool) -> Type<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let ID = <crate::StateAuthority::Domain as Hosted::Derivation::Domain>::ID;

	if Check {
		// Read-only check: verify facts, never regenerate inside `--Check`.
		crate::Facts::Ensure::Check(&LandRoot)
			.map_err(::Generator::Runtime::Error::Enum::Refused)?;

		crate::StateAuthority::Check(&LandRoot)
			.map_err(::Generator::Runtime::Error::Enum::Refused)?;

		println!("state authority: current");

		return Ok(());
	}

	// A plain generator run refreshes stale facts through the existing Rest
	// generator before deriving.
	crate::Facts::Ensure::Auto(&LandRoot)
		.map_err(::Generator::Runtime::Error::Enum::Refused)?;

	let Emitted = crate::Derivation::Catalog::Emit_One(ID, Machine, &LandRoot)
		.ok_or_else(|| {
			::Generator::Runtime::Error::Enum::Refused(format!(
				"derivation `{ID}` is not registered"
			))
		})?
		.map_err(|Why| {
			::Generator::Runtime::Error::Enum::Refused(Why.to_string())
		})?;

	let Changed = Emitted.iter().filter(|Each| Each.Changed).count();

	// `Catalog::Emit_One` runs the row's `Emit` closure, which writes the typed
	// TypeScript projection and publishes the derived rows into
	// `Target/Knowledge.redb`; `--Check` above stays read-only.
	println!("state authority: {Changed} artifact(s) changed");

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
use ::Runtime::Root;
