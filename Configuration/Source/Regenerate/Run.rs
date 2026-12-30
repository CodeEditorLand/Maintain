//! # Regenerate::Run: execute the ordered post-hold regeneration pipeline
//!
//! ## Contract
//!
//! - `Fn(DryRun) -> Type<()>`: with `DryRun == true`, print every stage in
//!   `Stage::Enum::All()` order with its owner, exact command and expected
//!   green/red states and change nothing.
//! - Without `DryRun`, run the stages in order and stop at the first red stage;
//!   the returned refusal names that stage's error.
//! - `MUST` use the existing owners: `Facts::Rest::Run`,
//!   `Codegen::Engine::All::Fn::Fn`, `Derivation::Catalog`,
//!   `Provenance::Run::Fn`, `Gate::Fn`, `Implementation::Derive::Write::Fn` and
//!   `Manual::Run::Fn`, plus `Store::Derived::Compact::Fn` for the pre-Gate
//!   store settle.
//! - Pre-Gate settle: at the start of the `MaintainGate` stage, before
//!   `Gate::Fn`, compact the Knowledge store at
//!   `Common::Profile::Layout::Build::StoreFile::Const` through
//!   `Store::Derived::Compact::Fn`; an absent store is a no-op, and the
//!   `compacted`/`no-op` boolean is logged. Compaction `MUST` stay the last
//!   store step before Gate: stages 1-4 write the store, and a single-region
//!   redb doubles its file on any page shortage, so compacting earlier lets
//!   the file regrow.
//! - `MUST NOT` reimplement a generator, gate or ledger.

/// Print or execute the one ordered regeneration pipeline.
pub fn Fn(DryRun:bool) -> Type<()> {
	let Root = ::Runtime::Root::Fn::Fn()?;

	if DryRun {
		for Stage in super::Stage::Enum::All() {
			println!(
				"regenerate: [{}/{}] {}",
				Stage.Order(),
				super::Stage::Enum::All().len(),
				Stage.Label()
			);

			println!("  owner: {}", Stage.Owner());

			println!("  command: {}", Stage.Command());

			println!("  green: {}", Stage.Green());

			println!("  red: {}", Stage.Red());
		}

		return Ok(());
	}

	let Total = super::Stage::Enum::All().len();

	for Stage in super::Stage::Enum::All() {
		println!("regenerate: [{}/{}] {}", Stage.Order(), Total, Stage.Label());

		match Stage {
			super::Stage::Enum::RestInspectFact => {
				crate::Facts::Rest::Run(&Root)
					.map_err(::Generator::Runtime::Error::Enum::Refused)?;
			},

			super::Stage::Enum::MaintainCodegen => {
				crate::Build::Order::Check(&Root)
					.map_err(::Generator::Runtime::Error::Enum::Refused)?;

				crate::Facts::Ensure::Auto_Gated(&Root)
					.map_err(::Generator::Runtime::Error::Enum::Refused)?;

				let Changed =
					crate::Codegen::Engine::All::Fn::Fn(&Root, false)?;

				for Name in Changed {
					println!("derived\t{Name}\tchanged");
				}
			},

			super::Stage::Enum::MaintainDerivations => {
				let Order = crate::Build::Order::Check(&Root)
					.map_err(::Generator::Runtime::Error::Enum::Refused)?;

				let Machine = crate::Derivation::Catalog::Shared_Machine();

				let Entries:Vec<crate::Derivation::Catalog::Entry> =
					crate::Derivation::Catalog::All()
						.into_iter()
						.filter(|Each| {
							Each.Ledger.Policy != "BuildOnly"
								&& Each.ID != "Maintain.Provenance"
						})
						.collect();

				let Preferred:Vec<String> =
					Entries.iter().map(|Each| Each.ID.to_string()).collect();

				for ID in
					crate::Build::Order::Sort_Producers(&Order, &Preferred)
				{
					if let Some(Entry) =
						Entries.iter().find(|Each| Each.ID == ID.as_str())
					{
						let Emitted =
							(Entry.Emit)(Machine, &Root).map_err(|Why| {
								::Generator::Runtime::Error::Enum::Refused(
									format!("{}: {Why}", Entry.ID),
								)
							})?;

						for Each in Emitted {
							if Each.Changed {
								println!(
									"derived\t{}\tchanged\t{}",
									Entry.ID,
									Each.Path.display()
								);
							}
						}
					}
				}

				crate::StateAuthority::Publish(&Root).map_err(|Why| {
					::Generator::Runtime::Error::Enum::Refused(format!(
						"Maintain.StateAuthority: {Why}"
					))
				})?;
			},

			super::Stage::Enum::MaintainProvenance => {
				println!(
					"provenance: changed={}",
					crate::Provenance::Run::Fn(&Root, false)
						.map_err(::Generator::Runtime::Error::Enum::Refused)?
						.Changed
				);
			},

			super::Stage::Enum::MaintainGate => {
				let Store_Path =
					Root.join(Common::Profile::Layout::Build::StoreFile::Const);

				let Compacted = if Store_Path.is_file() {
					Store::Derived::Compact::Fn(&Store_Path)
						.map_err(::Generator::Runtime::Error::Enum::Refused)?
				} else {
					false
				};

				println!(
					"compact: {}",
					if Compacted { "compacted" } else { "no-op" }
				);

				let mut Failed:Vec<String> = Vec::new();

				for Outcome in crate::Gate::Fn() {
					if !Outcome.Passed {
						Failed.push(format!(
							"{}: {}",
							Outcome.Name, Outcome.Detail
						));
					}
				}

				if !Failed.is_empty() {
					return Err(::Generator::Runtime::Error::Enum::Refused(
						format!(
							"regenerate gate failed: {}",
							Failed.join("; ")
						),
					));
				}

				println!("gate: all outcomes passed");
			},

			super::Stage::Enum::MaintainImplementation => {
				::Implementation::Derive::Write::Fn(&Root, &[])
					.map_err(::Generator::Runtime::Error::Enum::Refused)?;

				println!("implementation: updated");
			},

			super::Stage::Enum::MaintainManual => {
				let Changed = crate::Manual::Run::Fn(&Root, false, false)
					.map_err(::Generator::Runtime::Error::Enum::Refused)?;

				println!("manual: changed={Changed}");
			},
		}
	}

	println!("regenerate: all {Total} stages passed");

	Ok(())
}

use ::Generator::Runtime::Error::Result::Type;
