//! # Test::Validate::Incremental::Cache::incremental_gate_identity_includes_related_ledger_outputs: Incremental gate identity includes related ledger outputs.

/// Incremental gate identity includes related ledger outputs.
#[test]
fn incremental_gate_identity_includes_related_ledger_outputs() {
	let Outputs = Incremental::Related_Outputs("CodegenCheck");

	assert!(!Outputs.is_empty());

	assert!(
		Outputs
			.iter()
			.all(|Each| !Each.contains('#') && !Each.starts_with("Target/"))
	);

	let Related_Inputs = Incremental::Related_Inputs("CodegenCheck");

	assert!(!Related_Inputs.is_empty());

	let Inputs = Incremental::Declared_Inputs_With_Outputs("CodegenCheck", &[]);

	assert!(Inputs.iter().any(|Each| {
		Each.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::File
			&& Outputs.iter().any(|Output| *Output == Each.Value)
	}));

	assert!(Inputs.iter().any(|Each| {
		Each.Kind == ::GeneratorRegistry::Input::Input_Kind::Enum::File
			&& Related_Inputs.iter().any(|Input| *Input == Each.Value)
	}));

	assert_eq!(Incremental::Namespace_Of("Maintain.Gate"), "maintain-gate");

	assert_eq!(
		Incremental::Namespace_Of("Maintain.Validate"),
		"maintain-validate"
	);

	assert_eq!(Incremental::Namespace_Of("Regenerate"), "maintain-regenerate");
}

use LibraryMaintain::Validate::Incremental;
