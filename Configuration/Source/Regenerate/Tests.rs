//! # Regenerate::Tests: static invariants for the ordered post-hold pipeline

#[test]
fn Pipeline_Order_Is_Fixed() {
	let All = Stage::All();

	let Labels:Vec<&str> = All.iter().map(|Each| Each.Label()).collect();

	assert_eq!(
		Labels,
		vec![
			"Rest Inspect Fact",
			"Maintain Codegen",
			"Maintain Derivations",
			"Maintain Provenance",
			"Maintain Gate",
			"Maintain Implementation",
			"Maintain Manual",
		]
	);

	for (Index, Each) in All.iter().enumerate() {
		assert_eq!(Each.Order() as usize, Index + 1);
	}
}

#[test]
fn Every_Stage_Declares_Exact_Commands_And_Expected_States() {
	for Each in Stage::All() {
		assert!(!Each.Owner().is_empty());

		assert!(!Each.Command().is_empty());

		assert!(!Each.Green().is_empty());

		assert!(!Each.Red().is_empty());
	}

	assert!(Stage::RestInspectFact.Command().contains("Rest.exe Fact"));

	assert!(Stage::RestInspectFact.Command().contains("Element/Rest"));

	assert!(
		Stage::MaintainCodegen
			.Command()
			.contains("Codegen::Engine::All::Operations::Const")
	);

	assert!(Stage::MaintainDerivations.Command().contains("Derivations Emit"));

	assert!(Stage::MaintainProvenance.Command().contains("Provenance"));

	assert!(Stage::MaintainGate.Command().contains("Gate"));

	assert!(
		Stage::MaintainGate.Green().contains("Store::Derived::Compact::Fn")
	);

	assert!(Stage::MaintainGate.Green().contains("Target/Knowledge.redb"));

	assert!(Stage::MaintainGate.Red().contains("compaction"));

	assert!(Stage::MaintainImplementation.Command().contains("Implementation"));

	assert!(Stage::MaintainManual.Command().contains("Manual"));
}

#[test]
fn Pre_Gate_Settle_Compacts_The_Knowledge_Store_Between_Provenance_And_Gate() {
	let Source = include_str!("../Build/Pipeline.rs");

	let Provenance = Source
		.find("crate::Provenance::Run::Fn")
		.expect("Build::Pipeline must run Provenance::Run::Fn");

	let Compact = Source
		.find("Store::Derived::Compact::Fn(&Store_Path)")
		.expect("StoreCompact must compact the Knowledge store");

	let Gate =
		Source.find("crate::Gate::Fn()").expect("Gate must run Gate::Fn");

	assert!(
		Provenance < Compact,
		"compaction must run after the Provenance store write"
	);

	assert!(Compact < Gate, "compaction must run before Gate::Fn");

	assert!(
		Source.contains("Common::Profile::Layout::Build::StoreFile::Const"),
		"compaction must target the Knowledge store path"
	);

	assert!(
		Source.contains("Store_Path.is_file()"),
		"compaction must tolerate an absent store"
	);

	assert!(
		Source.contains("if Compacted { \"compacted\" } else { \"no-op\" }"),
		"compaction must log the compacted/no-op state"
	);

	let Ordered = crate::Build::Pipeline::Plan(
		std::path::Path::new("."),
		crate::Build::Pipeline::Selection::Regenerate,
	)
	.expect("regenerate plan");

	let At = |Node:crate::Build::Pipeline::Stage| {
		Ordered.iter().position(|Each| *Each == Node).expect("stage selected")
	};

	assert!(
		At(Stage::MaintainProvenance.Pipeline_Stage())
			< At(crate::Build::Pipeline::Stage::StoreCompact)
	);

	assert!(
		At(crate::Build::Pipeline::Stage::StoreCompact)
			< At(Stage::MaintainGate.Pipeline_Stage())
	);
}

#[test]
fn Regenerate_Stages_Project_The_Shared_Dag_Metadata() {
	for Each in Stage::All() {
		assert_eq!(Each.Label(), Each.Pipeline_Stage().Label());

		assert_eq!(Each.Owner(), Each.Pipeline_Stage().Owner());

		assert_eq!(Each.Command(), Each.Pipeline_Stage().Command());

		assert_eq!(Each.Green(), Each.Pipeline_Stage().Green());

		assert_eq!(Each.Red(), Each.Pipeline_Stage().Red());

		assert!(!Each.Stages().is_empty());

		for Node in Each.Stages() {
			assert_eq!(Stage::For_Pipeline_Stage(*Node), Some(Each));
		}
	}
}

use super::Stage::Enum as Stage;
