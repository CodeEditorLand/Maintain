//! # Test::Validate::Validator::BBTree::bbtree_adoption_generated_artifact_scan_flags_std_maps: BBTree adoption generated artifact scan flags std maps.

/// BBTree adoption generated artifact scan flags std maps.
#[test]
fn bbtree_adoption_generated_artifact_scan_flags_std_maps() {

	use Check::BBTree_Adoption::Run;

	let Fixture = Scratch("bbtree-adoption-generated");

	Write_Fixture(
		&Fixture,

		"Element/Sample/Configuration/Generated/Stale.rs",

		"pub fn Fn() -> std::collections::BTreeMap<String, String> { Default::default() }\n",
	);

	Write_Fixture(
		&Fixture,

		"Element/Sample/Configuration/Generated/Fresh.rs",

		"pub fn Fn() -> bbtree::unsync::BBTreeMap<String, String> { bbtree::unsync::BBTreeMap::new() }\n",
	);

	let Outcome = Run(&Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	});

	let Errors:Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 1, "{Errors:?}");

	assert!(
		Errors[0].contains("no-generated-std-map")
			&& Errors[0].contains("Stale.rs")
			&& Errors[0].contains("BTreeMap")
			&& Errors[0].contains("BBTreeMap"),

		"{Errors:?}"
	);

	assert!(!Errors[0].contains("Fresh.rs"), "{Errors:?}");

	assert!(
		Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-std-map-collection"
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
