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
//!   `Provenance::Run::Fn`, `Gate::Fn`, `Regenerate::Exchange::Run`,
//!   `Derive::Implementation::Derive::Write::Fn` and `Manual::Run::Fn`.
//! - `MUST NOT` reimplement a generator, gate or ledger.

/// Print or execute the one ordered regeneration pipeline.
pub fn Fn(DryRun:bool) -> Type<()> {

	let Root = crate::Runtime::Root::Fn::Fn()?;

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
					.map_err(crate::Runtime::Error::Enum::Refused)?;
			},

			super::Stage::Enum::MaintainCodegen => {
				crate::Build::Order::Check(&Root)
					.map_err(crate::Runtime::Error::Enum::Refused)?;

				crate::Facts::Ensure::Auto_Gated(&Root)
					.map_err(crate::Runtime::Error::Enum::Refused)?;

				let Changed =
					crate::Codegen::Engine::All::Fn::Fn(&Root, false)?;

				for Name in Changed {
					println!("derived\t{Name}\tchanged");
				}
			},

			super::Stage::Enum::MaintainDerivations => {
				let Order = crate::Build::Order::Check(&Root)
					.map_err(crate::Runtime::Error::Enum::Refused)?;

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
								crate::Runtime::Error::Enum::Refused(format!(
									"{}: {Why}",

									Entry.ID
								))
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
					crate::Runtime::Error::Enum::Refused(format!(
						"Maintain.StateAuthority: {Why}"
					))
				})?;
			},

			super::Stage::Enum::MaintainProvenance => {
				let Outcome = crate::Provenance::Run::Fn(&Root, false)
					.map_err(crate::Runtime::Error::Enum::Refused)?;

				println!("provenance: changed={}", Outcome.Changed);
			},

			super::Stage::Enum::MaintainGate => {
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
					return Err(crate::Runtime::Error::Enum::Refused(format!(
						"regenerate gate failed: {}",

						Failed.join("; ")
					)));
				}

				println!("gate: all outcomes passed");
			},

			super::Stage::Enum::ExchangeGeneration => {
				super::Exchange::Run(&Root)
					.map_err(crate::Runtime::Error::Enum::Refused)?;
			},

			super::Stage::Enum::MaintainImplementation => {
				crate::Derive::Implementation::Derive::Write::Fn(&Root, &[])
					.map_err(crate::Runtime::Error::Enum::Refused)?;

				println!("implementation: updated");
			},

			super::Stage::Enum::MaintainManual => {
				let Changed = crate::Manual::Run::Fn(&Root, false, false)
					.map_err(crate::Runtime::Error::Enum::Refused)?;

				println!("manual: changed={Changed}");
			},
		}
	}

	println!("regenerate: all {Total} stages passed");

	Ok(())
}

use crate::Runtime::Error::Result::Type;
