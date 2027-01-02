//! # Test::Validate::Naming::Full_Word::naming_scan_flags_abbreviations_and_action_names_but_preserves_language_names: Naming scan flags abbreviations and action names but preserves language names.

/// Naming scan flags abbreviations and action names but preserves language
/// names.
#[test]
fn naming_scan_flags_abbreviations_and_action_names_but_preserves_language_names()
 {
	use Check::Acronym_Naming::{Counts, Scan_Text};

	let mut Counts = Counts::default();

	Scan_Text(
		"Element/Example/Source/Library.rs",
		r##"
// Out_Dir in a line comment
const Text:&str = "Parser Out_Dir";
fn Legacy_Config() { let Out_Dir = 1; let _ = Err(1); }
fn ParseJson() {}
fn Build_Renderer() {}
"##,
		&mut Counts,
	);

	assert!(Counts.Abbreviations.contains_key("Out_Dir"));

	assert!(Counts.Abbreviations.contains_key("Legacy_Config"));

	assert!(Counts.Action_Names.contains_key("Build_Renderer"));

	assert!(Counts.Words.contains_key("ParseJson"));

	for Skipped in ["Err", "Parser"] {
		assert!(!Counts.Abbreviations.contains_key(Skipped), "{Skipped}");

		assert!(!Counts.Action_Names.contains_key(Skipped), "{Skipped}");
	}
}

use LibraryMaintain::Validate::Check;
