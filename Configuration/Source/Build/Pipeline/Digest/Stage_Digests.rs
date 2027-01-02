//! # Build::Pipeline::Digest::Stage_Digests: compute the four semantic
//! checkpoint digests for one stage

pub(crate) fn Fn(
	Root: &Path,

	Node: Stage,
) -> Option<crate::Regenerate::Checkpoint::Digests> {
	let Input = match Node {
		Stage::RestInspectFact | Stage::Facts => {
			let Input =
				Rest::CLI::Run::Inspect::Fact::Stage::Input_Digest(Root);

			let State =
				Rest::CLI::Run::Inspect::Fact::Stage::State_Digest(Root)
					.unwrap_or_else(|| String::from("missing"));

			Combine(&[&Input, &State])
		},

		Stage::OrderCheck => {
			Gate_Row_Inputs_Digest(
				Root,
				"BuildOrderCheck",
				&[
					"Element/Maintain/Configuration/Source/Build/Order.rs",
					"Element/Maintain/Configuration/Source/Build/Order",
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry/**",
					"Element/Maintain/GeneratorRegistry/Source",
				],
			)
		},

		Stage::Codegen => Codegen_Inputs_Digest(Root),

		Stage::Derivations => Derivations_Inputs_Digest(Root),

		Stage::StateAuthorityPublish => StateAuthority_Inputs_Digest(Root)?,

		Stage::RegistryProjectionPublish => {
			let Input = Ledger_Inputs_Digest(
				Root,
				"Maintain.Registry",
				&[
					"Element/Maintain/Configuration/Source/Registry.rs",
					"Element/Maintain/Configuration/Source/Registry",
					"Element/Maintain/GeneratorRegistry/Source",
				],
			);

			let Output = Ledger_Outputs_Digest(
				Root,
				"Maintain.Registry",
				&["Target/Knowledge.redb#DerivedGenerationRegistry"],
			);

			Combine(&[&Input, &Output])
		},


		Stage::StoreCompact => ::Facts::Check::Store_Digest(Root),

		Stage::Gate => crate::Gate::Stage::Input_Digest(Root),


		Stage::Manual => Manual_Inputs_Digest(Root)?,
	};

	let Owner = Owner_Digest(Root, Node);

	let Generator = Node.Generator();

	let Configuration = crate::Regenerate::Checkpoint::Configuration_Digest(
		Node.Checkpoint_Key(),
		&[("stage", Node.ID()), ("schema", "land.build-pipeline/1")],
	);

	Some(crate::Regenerate::Checkpoint::Digests::New(
		&Input,
		&Owner,
		&Generator,
		&Configuration,
	))
}

use std::path::Path;

use crate::Build::Pipeline::{
	Digest::{
		Codegen_Inputs_Digest::Fn as Codegen_Inputs_Digest,
		Combine::Fn as Combine,
		Derivations_Inputs_Digest::Fn as Derivations_Inputs_Digest,
		Gate_Row_Inputs_Digest::Fn as Gate_Row_Inputs_Digest,
		Ledger_Inputs_Digest::Fn as Ledger_Inputs_Digest,
		Ledger_Outputs_Digest::Fn as Ledger_Outputs_Digest,
		Manual_Inputs_Digest::Fn as Manual_Inputs_Digest,
		Owner_Digest::Fn as Owner_Digest,
		StateAuthority_Inputs_Digest::Fn as StateAuthority_Inputs_Digest,
	},
	Stage::Enum as Stage,
};
