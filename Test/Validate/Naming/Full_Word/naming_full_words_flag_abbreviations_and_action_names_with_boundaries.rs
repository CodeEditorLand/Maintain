//! # Test::Validate::Naming::Full_Word::naming_full_words_flag_abbreviations_and_action_names_with_boundaries: Naming full words flag abbreviations and action names with boundaries.

/// Naming full words flag abbreviations and action names with boundaries.
#[test]
fn naming_full_words_flag_abbreviations_and_action_names_with_boundaries() {

	use Check::Acronym_Naming::{
		Find_Abbreviation,
		Find_Action,
		Normalize_Abbreviation,
		Normalize_Action,
	};

	assert_eq!(Find_Abbreviation("Out_Dir"), Some(("Dir", "Directory")));

	assert_eq!(Find_Abbreviation("Ignore_Dirs"), Some(("Dirs", "Directories")));

	assert_eq!(Find_Abbreviation("Env_Pairs"), Some(("Env", "Environment")));

	assert_eq!(
		Find_Abbreviation("BuildConfig"),

		Some(("Config", "Configuration"))
	);

	assert_eq!(Normalize_Abbreviation("Out_Dir"), "Out_Directory");

	assert_eq!(Normalize_Abbreviation("Ignore_Dirs"), "Ignore_Directories");

	assert_eq!(Normalize_Abbreviation("Env_Pairs"), "Environment_Pairs");

	assert_eq!(Normalize_Abbreviation("BuildConfig"), "BuildConfiguration");

	for Canonical in [
		"Configuration",

		"Environment",

		"Directory",

		"Argument",

		"Source",

		"Destination",

		"Message",

		"Request",

		"Response",

		"Error",

		"Function",

		"Err",

		"Fn",

		"FnOnce",
	] {
		assert_eq!(Find_Abbreviation(Canonical), None, "{Canonical}");

		assert_eq!(Normalize_Abbreviation(Canonical), Canonical, "{Canonical}");
	}

	assert_eq!(Find_Action("Parser"), Some(("Parser", "Parse")));

	assert_eq!(Find_Action("ConfigValidator"), Some(("Validator", "Validate")));

	assert_eq!(Find_Action("Renderer"), Some(("Renderer", "Render")));

	assert_eq!(Normalize_Action("ConfigValidator"), "ConfigValidate");

	assert_eq!(Normalize_Action("Renderer"), "Render");

	for Canonical in [
		"Parse",

		"Validate",

		"Render",

		"Resolve",

		"Build",

		"Read",

		"Write",

		"Collect",

		"Normalize",

		"Convert",

		"Err",

		"Fn",
	] {
		assert_eq!(Find_Action(Canonical), None, "{Canonical}");

		assert_eq!(Normalize_Action(Canonical), Canonical, "{Canonical}");
	}
}

use LibraryMaintain::Validate::Check;
