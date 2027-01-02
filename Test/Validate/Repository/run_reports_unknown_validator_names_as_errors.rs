//! # Test::Validate::Repository::run_reports_unknown_validator_names_as_errors: Run reports unknown validator names as errors.

/// Run reports unknown validator names as errors.
#[test]
fn run_reports_unknown_validator_names_as_errors() {

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Root()),

		Only:Some(vec![String::from("does-not-exist")]),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = LibraryMaintain::Validate::Run(&Options);

	let Errors:Vec<&Report::Result> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.collect();

	assert!(!Errors.is_empty());

	assert!(Errors.iter().any(|Each| {
		Each.Check.contains("unknown validator 'does-not-exist'")
	}));
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Core::Root::Fn as Root;
