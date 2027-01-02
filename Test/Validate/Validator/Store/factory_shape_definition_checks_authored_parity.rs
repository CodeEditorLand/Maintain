//! # Test::Validate::Validator::Store::factory_shape_definition_checks_authored_parity: Factory shape definition checks authored parity.

/// Factory shape definition checks authored parity.
#[test]
fn factory_shape_definition_checks_authored_parity() {

	use Check::Factory_Shape_Definition::Run;

	let Fixture = Scratch("factory-shape-definition");

	let Relative = "Substrate/Factory/Source/Definition.rs";

	let Real = std::fs::read_to_string(Root().join(Relative)).expect("read Definition.rs");

	Write_Fixture(&Fixture, Relative, &Real);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	let Good = Run(&Validate_Options);

	assert!(
		Good.Results.iter().all(|Each| Each.Level != Report::Level::Error),

		"{:?}",

		Good.Results
	);

	Write_Fixture(
		&Fixture,

		Relative,

		"L! {\n\tatom Bare = quote { #Input };\n\tshape Probe(Value) = quote { #Value };\n}\n",
	);

	let Bad = Run(&Validate_Options);

	assert!(
		Bad.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "shape-definition"
		}),

		"{:?}",

		Bad.Results
	);

	Write_Fixture(&Fixture, Relative, "L! {\n\tshape\n}\n");

	let Malformed = Run(&Validate_Options);

	assert!(
		Malformed.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "definition"
		}),

		"{:?}",

		Malformed.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Core::Root::Fn as Root;
use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
