//! # Test::Validate::Validator::Store::shape_exhaustiveness_fails_closed_without_facts: Shape exhaustiveness fails closed without facts.

/// Shape exhaustiveness fails closed without facts.
#[test]
fn shape_exhaustiveness_fails_closed_without_facts() {

	use Check::Shape_Exhaustiveness::Run;

	let Fixture = Scratch("shape-exhaustiveness");

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error && Each.Check == "derive"
		}),

		"{:?}",

		Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
