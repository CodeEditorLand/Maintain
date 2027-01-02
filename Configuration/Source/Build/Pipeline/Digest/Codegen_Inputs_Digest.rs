//! # Build::Pipeline::Digest::Codegen_Inputs_Digest: digest the codegen stage
//! semantic inputs

pub(crate) fn Fn(Root: &Path) -> String {
	let mut Parts: Vec<String> =
		vec![String::from("land.build-pipeline-codegen/1")];

	for (Name, Operation) in
		crate::Registry::Codegen::Table::VerbTable::Operations::Const.iter()
	{
		let mut Digest = String::from("unregistered");

		if let Some(Row) = crate::Registry::Codegen::Find::Fn(*Operation) {
			if let Some(Generator) =
				::GeneratorRegistry::Generator::Generators::Fn().iter().find(|Each| {
					Each.ID == crate::Registry::Codegen::Ledger_ID::Fn(Row)
				}) {
				let Input =
					::Generator::Provenance::Digest::Declared::Inputs_Digest::Fn(
						Root,
						Generator.Inputs,
					);

				let Outputs = ::Generator::Provenance::Digest::Declared::Outputs::Fn(
					Root,
					Generator.Outputs,
				);

				let Output = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

				Digest = format!(
					"{}@{}:{}:{}",
					Generator.ID, Generator.Version, Input, Output
				);
			}
		}

		Parts.push(format!("{Name}\t{Digest}"));
	}

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	Hosted::Digest::Parts::Fn(&Refs)
}

use std::path::Path;
