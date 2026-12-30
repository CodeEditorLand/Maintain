//! # Regenerate::Tests: static invariants for the ordered post-hold pipeline

use super::Stage::Enum as Stage;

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
		Stage::MaintainGate
			.Green()
			.contains("Store::Derived::Compact::Fn")
	);

	assert!(Stage::MaintainGate.Green().contains("Target/Knowledge.redb"));

	assert!(Stage::MaintainGate.Red().contains("compaction"));

	assert!(Stage::MaintainImplementation.Command().contains("Implementation"));

	assert!(Stage::MaintainManual.Command().contains("Manual"));
}

#[test]
fn Pre_Gate_Settle_Compacts_The_Knowledge_Store_Between_Provenance_And_Gate() {
	let Source = include_str!("Run.rs");

	let Provenance = Source
		.find("crate::Provenance::Run::Fn")
		.expect("Regenerate must run Provenance::Run::Fn");

	let Gate_Arm = Source
		.split("super::Stage::Enum::MaintainGate =>")
		.nth(1)
		.expect("Regenerate must handle MaintainGate");

	let Compact = Gate_Arm
		.find("Store::Derived::Compact::Fn(&Store_Path)")
		.expect("MaintainGate must compact the Knowledge store before Gate");

	let Gate = Gate_Arm
		.find("crate::Gate::Fn()")
		.expect("MaintainGate must run Gate::Fn");

	assert!(
		Provenance
			< Source
				.find("Store::Derived::Compact::Fn(&Store_Path)")
				.expect("Regenerate must compact the Knowledge store"),
		"compaction must run after the Provenance store write"
	);

	assert!(Compact < Gate, "compaction must run before Gate::Fn");

	assert!(
		Gate_Arm.contains("Common::Profile::Layout::Build::StoreFile::Const"),
		"compaction must target the Knowledge store path"
	);

	assert!(
		Gate_Arm.contains("Store_Path.is_file()"),
		"compaction must tolerate an absent store"
	);

	assert!(
		Gate_Arm.contains("if Compacted { \"compacted\" } else { \"no-op\" }"),
		"compaction must log the compacted/no-op state"
	);
}
