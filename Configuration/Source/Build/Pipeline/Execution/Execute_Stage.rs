//! # Build::Pipeline::Execution::Execute_Stage: execute one semantic stage body
//! and return its result

pub(crate) fn Fn(
	Node: Stage,

	Root: &Path,

	Mode: &str,
) -> Result<Stage_Result, String> {
	match Node {
		Stage::RestInspectFact => {
			::Facts::Rest::Run(Root)?;

			Ok(Stage_Result::New(false, "fact rows published"))
		},

		Stage::OrderCheck => {
			crate::Build::Order::Check(Root)?;

			Ok(Stage_Result::New(false, "build order accepted"))
		},

		Stage::Facts => {
			let Outcome = ::Facts::Ensure::Auto_Gated(Root)?;

			Ok(Stage_Result::New(Outcome.Regenerated, "facts current"))
		},

		Stage::Codegen => {
			let Changed = crate::Codegen::Engine::All::Fn::Fn(Root, false)
				.map_err(Reason)?;

			for Name in &Changed {
				println!("derived\t{Name}\tchanged");
			}

			Ok(Stage_Result::New(!Changed.is_empty(), "codegen complete"))
		},

		Stage::Derivations => {
			let Order = crate::Build::Order::Check(Root)?;

			let Machine = crate::Derivation::Catalog::Shared_Machine();

			let Entries: Vec<crate::Derivation::Catalog::Entry> =
				crate::Derivation::Catalog::All()
					.into_iter()
					.filter(Derivation_Selected)
					.collect();

			let Preferred: Vec<String> =
				Entries.iter().map(|Each| Each.ID.to_string()).collect();

			let mut Changed = false;

			for ID in crate::Build::Order::Sort_Producers(&Order, &Preferred) {
				if let Some(Entry) =
					Entries.iter().find(|Each| Each.ID == ID.as_str())
				{
					let Emitted = (Entry.Emit)(Machine, Root)
						.map_err(|Why| format!("{}: {Why}", Entry.ID))?;

					for Each in Emitted {
						if Each.Changed {
							Changed = true;

							println!(
								"derived\t{}\tchanged\t{}",
								Entry.ID,
								Each.Path.display()
							);
						}
					}
				}
			}

			Ok(Stage_Result::New(Changed, "catalog domains emitted"))
		},

		Stage::StateAuthorityPublish => {
			let Changed = ::StateAuthority::Derived::Publish::Fn(Root)
				.map_err(|Why| format!("Maintain.StateAuthority: {Why}"))?;

			Ok(Stage_Result::New(Changed > 0, "state authority published"))
		},

		Stage::RegistryProjectionPublish => {
			let Changed = crate::Registry::Projection::Publish(Root)
				.map_err(|Why| format!("Maintain.Registry: {Why}"))?;

			Ok(Stage_Result::New(Changed, "registry projection published"))
		},


		Stage::StoreCompact => {
			let Store_Path =
				Root.join(Common::Profile::Layout::Build::StoreFile::Const);

			let Compacted = if Store_Path.is_file() {
				Store::Derived::Compact::Fn(&Store_Path)?
			} else {
				false
			};

			println!(
				"compact: {}",
				if Compacted { "compacted" } else { "no-op" }
			);

			Ok(Stage_Result::New(Compacted, "store settle complete"))
		},

		Stage::Gate => {
			let mut Failed: Vec<String> = Vec::new();

			for Outcome in crate::Gate::Fn() {
				if !Outcome.Passed {
					Failed
						.push(format!("{}: {}", Outcome.Name, Outcome.Detail));
				}
			}

			if !Failed.is_empty() {
				return Err(format!(
					"{Mode} gate failed: {}",
					Failed.join("; ")
				));
			}

			if Mode == "regenerate" {
				println!("gate: all outcomes passed");
			}

			Ok(Stage_Result::New(false, "gate passed"))
		},


		Stage::Manual => {
			let Changed = crate::Manual::Run::Fn(Root, false, false)?;

			if Mode == "regenerate" {
				println!("manual: changed={Changed}");
			}

			Ok(Stage_Result::New(Changed, "manual written"))
		},
	}
}

use std::path::Path;

use crate::Build::Pipeline::{
	Digest::Derivation_Selected::Fn as Derivation_Selected,
	Execution::Reason::Fn as Reason,
	Stage::Enum as Stage,
	Stage_Result::Struct as Stage_Result,
};
