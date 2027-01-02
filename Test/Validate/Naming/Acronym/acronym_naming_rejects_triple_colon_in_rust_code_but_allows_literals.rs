//! # Test::Validate::Naming::Acronym::acronym_naming_rejects_triple_colon_in_rust_code_but_allows_literals: Acronym naming rejects triple colon in Rust code but allows literals.

/// Acronym naming rejects triple colon in Rust code but allows literals.
#[test]
fn acronym_naming_rejects_triple_colon_in_rust_code_but_allows_literals() {

	use Check::Acronym_Naming::{Baseline_Relative, Counts, Run, Scan_Text};

	let mut Counts = Counts::default();

	Scan_Text(
		"Element/Example/Source/Library.rs",

		"struct Row { Field:::Crate::Path }\nconst Regex:&str = r\"(?:::Fn)?\";\nconst Text:&str = \"Field:::Crate\";\n// Field:::Crate in comment\n",

		&mut Counts,
	);

	let Sites = Counts
		.Corrupted_Paths
		.get("Element/Example/Source/Library.rs")
		.expect("corrupted path site");

	assert_eq!(
		Sites,

		&vec![String::from("Element/Example/Source/Library.rs:1")]
	);

	let Fixture = Scratch("triple-colon");

	Write_Fixture(
		&Fixture,

		"Element/Example/Source/Library.rs",

		"struct Row { Field:::Crate::Path }\nconst Regex:&str = r\"(?:::Fn)?\";\nconst Text:&str = \"Field:::Crate\";\n// Field:::Crate in comment\n",
	);

	Write_Fixture(&Fixture, Baseline_Relative, r#"{"Schema":2,"Words":[]}"#);

	let Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Options);

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("invalid triple-colon token")

				&& Each.contains("Element/Example/Source/Library.rs:1")
		}),

		"{Errors:?}"
	);

	assert_eq!(Errors.len(), 1, "{Errors:?}");

	let Clean = Scratch("triple-colon-clean");

	Write_Fixture(
		&Clean,

		"Element/Example/Source/Literals.rs",

		"const Regex:&str = r\"(?:::Fn)?\";\nconst Text:&str = \"Field:::Crate\";\n// Field:::Crate in comment\n",
	);

	Write_Fixture(&Clean, Baseline_Relative, r#"{"Schema":2,"Words":[]}"#);

	let Clean_Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Clean);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
