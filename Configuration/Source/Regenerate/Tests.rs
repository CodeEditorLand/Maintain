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

			"Exchange Generation",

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
		Stage::ExchangeGeneration
			.Command()
			.contains("Exchange.exe Generation --Root")
	);

	assert!(Stage::MaintainImplementation.Command().contains("Implementation"));

	assert!(Stage::MaintainManual.Command().contains("Manual"));
}
