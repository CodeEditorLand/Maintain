//! # Test::Validate::Selection::Impact::impact_selection_parses_porcelain_lines_and_full_request: Impact selection parses porcelain lines and full request.

/// Impact selection parses porcelain lines and full request.
#[test]
fn impact_selection_parses_porcelain_lines_and_full_request() {

	assert_eq!(
		Select::Parse_Porcelain(
			" M Element/Maintain/Configuration/Source/Validate/Select.rs"
		),

		vec!["Element/Maintain/Configuration/Source/Validate/Select.rs"]
	);

	assert_eq!(
		Select::Parse_Porcelain("?? Element/New File.rs"),

		vec!["Element/New File.rs"]
	);

	assert_eq!(
		Select::Parse_Porcelain("R  old.rs -> new.rs"),

		vec!["old.rs", "new.rs"]
	);

	let Full =
		Select::Build(&Root(), &Select::Request::default()).expect("full plan");

	assert_eq!(Full.Mode, Select::Mode::Full);

	assert_eq!(
		Full.Validators.len(),

		LibraryMaintain::Registry::Validators::Fn().len()
	);

	assert_eq!(Full.Scenarios.len(), ::Scenario::Builtin::Identifiers().len());

	assert!(Full.Changed.is_empty());

	assert!(Full.Unmapped.is_empty());
}

use LibraryMaintain::Validate::Select;

use crate::Support::Core::Root::Fn as Root;
