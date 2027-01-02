//! # Test::Validate::Selection::Impact::impact_selection_owner_and_generator_inputs_are_validated: Impact selection owner and generator inputs are validated.

/// Impact selection owner and generator inputs are validated.
#[test]
fn impact_selection_owner_and_generator_inputs_are_validated() {

	let Owner_Request = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:vec![String::from("Maintain")],

		Generators:Vec::new(),

		Shards:Vec::new(),
	};

	let Owner_Plan =
		Select::Build(&Root(), &Owner_Request).expect("owner plan");

	assert_eq!(Owner_Plan.Mode, Select::Mode::Selected);

	assert_eq!(
		Owner_Plan.Validators.len(),

		LibraryMaintain::Registry::Validators::Fn().len()
	);

	assert!(!Owner_Plan.Generators.is_empty());

	let Generator_Request = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:Vec::new(),

		Generators:vec![String::from("Maintain.Codegen.Endpoint")],

		Shards:Vec::new(),
	};

	let Generator_Plan =
		Select::Build(&Root(), &Generator_Request).expect("generator plan");

	assert!(
		Names(&Generator_Plan.Generators)
			.iter()
			.any(|Each| Each == "Maintain.Codegen.Endpoint")
	);

	assert!(
		Names(&Generator_Plan.Gates).iter().any(|Each| Each == "CodegenCheck")
	);

	let Unknown_Owner = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:vec![String::from("Missing")],

		Generators:Vec::new(),

		Shards:Vec::new(),
	};

	let Owner_Error = Select::Build(&Root(), &Unknown_Owner)
		.expect_err("unknown owner must be refused");

	assert!(Owner_Error.contains("unknown owner 'Missing'"), "{Owner_Error}");

	let Unknown_Generator = Select::Request {
		Changed:false,

		Affected:Vec::new(),

		Owners:Vec::new(),

		Generators:vec![String::from("Maintain.Missing")],

		Shards:Vec::new(),
	};

	let Generator_Error = Select::Build(&Root(), &Unknown_Generator)
		.expect_err("unknown generator must be refused");

	assert!(
		Generator_Error.contains("unknown generator 'Maintain.Missing'"),

		"{Generator_Error}"
	);
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
use crate::Support::Selection::Names::Fn as Names;
