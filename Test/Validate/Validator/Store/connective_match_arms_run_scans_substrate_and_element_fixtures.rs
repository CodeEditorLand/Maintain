//! # Test::Validate::Validator::Store::connective_match_arms_run_scans_substrate_and_element_fixtures: Connective match arms run scans substrate and element fixtures.

/// Connective match arms run scans substrate and element fixtures.
#[test]
fn connective_match_arms_run_scans_substrate_and_element_fixtures() {

	use Check::Connective_Match_Arms::Run;

	let Fixture = Scratch("connective-match-arms");

	let Duplicated = r#"
fn Route(k: &str) -> i32 {
    Compositional::Lookup! {
        Match: k,
        Rows: { "x" => 1, "y" => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "x" => 1,
        _ => 0,
    }
}
"#;

	Write_Fixture(&Fixture, "Substrate/Probe/Source/Duplicate.rs", Duplicated);

	Write_Fixture(&Fixture, "Element/Probe/Source/Clean.rs", "fn Hand(k: &str) -> i32 {\n    match k {\n        \"z\" => 1,\n        _ => 0,\n    }\n}\n");

	Write_Fixture(&Fixture, "Substrate/Documentation/Duplicate.rs", Duplicated);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& Each.Check == "match-arm-duplicate"
				&& Each.Detail.contains("Substrate/Probe/Source/Duplicate.rs")
		}),

		"{:?}",

		Outcome.Results
	);

	assert!(
		!Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Error
				&& (Each.Detail.contains("Element/Probe/Source/Clean.rs")
					|| Each.Detail.contains("Documentation/Duplicate.rs"))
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
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
