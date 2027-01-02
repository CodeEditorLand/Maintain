//! # CLI::Run::Generate::SourceInventory: derive, publish or check the first-party source inventory
//!
//! ## Contract
//!
//! - `Fn(Check) -> Type<()>`: the `SourceInventory` verb over
//!   `Derivation::SourceInventory` directly (the catalog row
//!   `Maintain.SourceInventory` was removed; the persisted single
//!   `DerivedSourceInventory` kind remains as the explicit CLI cache).
//!   - With `--Check`, derive in memory and compare the fresh count/digest and
//!     rows against the published `DerivedSourceInventory` redb rows/metadata,
//!     writes nothing and refuses with the stale or tampered cause when they
//!     differ.
//!   - Otherwise derive the snapshot and publish the one compact
//!     `SourceInventory` derived kind through the cache owner; no generated
//!     Rust/TS data shard is written.
//! - `MUST` keep all scanning, parsing, projection and comparison in
//!   `crate::Derivation::SourceInventory` and `Store::Derived::SourceInventory`;
//!   this handler only maps the verb onto those owners.
//!
//! ## Limits
//!
//! - Owns one `CLI::Verb::Enum` arm; `Maintain Derivations` no longer carries a
//!   SourceInventory catalog row or gate.

/// Derive, publish or check the canonical first-party source inventory.
pub fn Fn(Check: bool) -> ErrorResultType<()> {
	let LandRoot = Root::Fn::Fn()?;

	if Check {
		let _Read_Only = ::Facts::Read_Only::Enter();

		crate::Derivation::SourceInventory::Check(&LandRoot).map_err(|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(format!(
				"source inventory is stale: {Why}"
			))
		})?;

		println!("source inventory: current");

		return Ok(());
	}

	let Rows = crate::Derivation::SourceInventory::Publish(&LandRoot)
		.map_err(|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(Why)
		})?;

	println!("source inventory: published ({Rows} row(s) cached)");

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
