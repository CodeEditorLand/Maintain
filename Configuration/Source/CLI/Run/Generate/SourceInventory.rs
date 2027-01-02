//! # CLI::Run::Generate::SourceInventory: derive, publish or check the first-party source inventory
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `SourceInventory` verb over the catalog row
//!   `Maintain.SourceInventory` on `Catalog::Shared_Machine()`.
//!   - With `--Check`, `Catalog::Check_One` derives in memory, compares the fresh
//!     count/digest and rows against the published `DerivedSourceInventory`
//!     redb rows/metadata (the catalog Check behavior also runs
//!     `SourceInventory::Check`), writes nothing and refuses with the stale or
//!     tampered cause when they differ.
//!   - Otherwise `Catalog::Emit_One` derives the snapshot and publishes the one
//!     compact `SourceInventory` derived kind through the catalog row; no
//!     generated Rust/TS data shard is written.
//! - `MUST` keep all scanning, parsing, projection and comparison in
//!   `crate::Derivation::SourceInventory` and `Store::Derived::SourceInventory`;
//!   this handler only maps the verb onto the catalog row.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; the generic `Maintain Derivations
//!   Emit|Check --Only Maintain.SourceInventory` reaches the same row.

/// Derive, publish or check the canonical first-party source inventory.
pub fn Fn(Check: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	let Machine = crate::Derivation::Catalog::Shared_Machine();

	let ID = <crate::Derivation::SourceInventory::Domain as Hosted::Derivation::Domain>::ID;

	let Missing = || {
		::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
			"derivation `{ID}` is not registered"
		))
	};

	if Check {
		let _Read_Only = ::Facts::Read_Only::Enter();

		let Stale = crate::Derivation::Catalog::Check_One(ID, Machine, &LandRoot)
			.ok_or_else(Missing)?
			.map_err(|Why| {
				::Generator::Runtime::Error::RuntimeErrorEnum::Refused(Why.to_string())
			})?;

		if !Stale.is_empty() {
			return Err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
				format!("source inventory is stale: {}", Stale.join("; ")),
			));
		}

		println!("source inventory: current");

		return Ok(());
	}

	let Emitted = crate::Derivation::Catalog::Emit_One(ID, Machine, &LandRoot)
		.ok_or_else(Missing)?
		.map_err(|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(Why.to_string())
		})?;

	let Changed = Emitted.iter().filter(|Each| Each.Changed).count();

	println!("source inventory: published ({Changed} artifact(s) changed)");

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
