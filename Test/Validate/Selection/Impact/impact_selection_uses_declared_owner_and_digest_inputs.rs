//! # Test::Validate::Selection::Impact::impact_selection_uses_declared_owner_and_digest_inputs: Impact selection uses declared owner and digest inputs.

/// Impact selection uses declared owner and digest inputs.
#[test]
fn impact_selection_uses_declared_owner_and_digest_inputs() {
	let Owner_Request = Select::Request {
		Changed: false,

		Affected: Vec::new(),

		Owners: vec![String::from("Exchange")],

		Generators: Vec::new(),

		Shards: Vec::new(),
	};

	let Owner_Plan =
		Select::Build(&Root(), &Owner_Request).expect("owner plan");

	assert_eq!(Owner_Plan.Mode, Select::Mode::Selected);

	assert!(
		Owner_Plan.Validators.iter().any(|Each| {
			Each.Name == "provenance"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("owner Exchange")
						&& Reason.contains("declared owner input Exchange")
				})
		}),
		"declared owner input must map Exchange to provenance: {:?}",
		Owner_Plan.Validators
	);

	let Generator_Request = Select::Request {
		Changed: false,

		Affected: Vec::new(),

		Owners: Vec::new(),

		Generators: vec![String::from("Maintain.Registry")],

		Shards: Vec::new(),
	};

	let Generator_Plan =
		Select::Build(&Root(), &Generator_Request).expect("generator plan");

	assert_eq!(Generator_Plan.Mode, Select::Mode::Selected);

	assert!(
		Generator_Plan.Validators.iter().any(|Each| {
			Each.Name == "derivations"
				&& Each.Reasons.iter().any(|Reason| {
					Reason.contains("Maintain.Registry")
						&& Reason.contains("declared digest input")
						&& Reason.contains("DerivedGenerationRegistry")
				})
		}),
		"declared digest input must map Maintain.Registry to derivations: {:?}",
		Generator_Plan.Validators
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
