//! # Test::Validate::Validator::BBTree::bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings: BBTree adoption flags std maps and allows bbtree and strings.

/// BBTree adoption flags std maps and allows bbtree and strings.
#[test]
fn bbtree_adoption_flags_std_maps_and_allows_bbtree_and_strings() {
	use Check::BBTree_Adoption::Run;

	let Fixture = Scratch("bbtree-adoption");

	Write_Fixture(
		&Fixture,
		"Element/Sample/Source/Bad.rs",
		"use std::collections::HashMap;\n\nfn Fn() {\n\tlet mut Map:HashMap<String, String> = HashMap::new();\n\tMap.insert(String::from(\"a\"), String::from(\"b\"));\n}\n",
	);

	Write_Fixture(
		&Fixture,
		"Element/Sample/Source/Import_Only.rs",
		"use std::collections::{BTreeMap, BTreeSet};\n",
	);

	Write_Fixture(
		&Fixture,
		"Substrate/Sample/Source/Good.rs",
		"use bbtree::unsync::{BBTreeMap, BBTreeSet};\n\nfn Fn() {\n\tlet mut Map:BBTreeMap<String, String> = BBTreeMap::new();\n\tlet mut Set:BBTreeSet<String> = BBTreeSet::new();\n\tMap.remove(\"a\");\n\tSet.insert(String::from(\"b\"));\n}\n",
	);

	Write_Fixture(
		&Fixture,
		"Element/Maintain/Configuration/Source/Policy/Registry.rs",
		"#[derive(Default)]\npub struct Row {\n\t#[schemars(with = \"std::collections::BTreeMap<String, String>\")]\n\tpub EffectiveLatest:bbtree::unsync::BBTreeMap<String, String>,\n}\nconst Tokens:&[&str] = &[\"HashMap::is_empty\", \"std::collections::BTreeMap\"];\n// HashMap and BTreeSet in prose are ignored.\n",
	);

	Write_Fixture(
		&Fixture,
		"Element/Sample/Source/Template.rs",
		"const Template:&str = \"pub fn Fn() -> std::collections::BTreeMap<String, String> { Default::default() }\";\n",
	);

	Write_Fixture(
		&Fixture,
		"Element/Sample/Configuration/Generated/Stale.rs",
		"pub fn Fn() -> std::collections::BTreeMap<String, String> { Default::default() }\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root: Some(Fixture.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	let Errors: Vec<String> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| format!("{} :: {}", Each.Check, Each.Detail))
		.collect();

	assert_eq!(Errors.len(), 7, "{Errors:?}");

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/Bad.rs")
				&& Each.contains("HashMap")
				&& Each.contains("BBTreeMap")
		}),
		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/Import_Only.rs")
				&& Each.contains("BTreeMap")
		}),
		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/Import_Only.rs")
				&& Each.contains("BTreeSet")
		}),
		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Source/Template.rs")
				&& Each.contains("no-generated-template-std-map")
				&& Each.contains("BTreeMap")
				&& Each.contains("BBTreeMap")
		}),
		"{Errors:?}"
	);

	assert!(
		Errors.iter().any(|Each| {
			Each.contains("Element/Sample/Configuration/Generated/Stale.rs")
				&& Each.contains("no-generated-std-map")
				&& Each.contains("BTreeMap")
				&& Each.contains("BBTreeMap")
		}),
		"{Errors:?}"
	);

	assert!(
		!Errors.iter().any(|Each| {
			Each.contains("Policy/Registry.rs") || Each.contains("Good.rs")
		}),
		"{Errors:?}"
	);

	let Clean = Scratch("bbtree-adoption-clean");

	Write_Fixture(
		&Clean,
		"Element/Sample/Source/Good.rs",
		"use bbtree::unsync::BBTreeMap;\n\npub fn Fn() -> BBTreeMap<String, String> { BBTreeMap::new() }\n",
	);

	let Clean_Options = Options::ValidateModelOptionsRow {
		Root: Some(Clean.clone()),
		..Options::ValidateModelOptionsRow::default()
	};

	let Clean_Outcome = Run(&Clean_Options);

	assert_eq!(Clean_Outcome.Counts().Error, 0, "{:?}", Clean_Outcome.Results);

	assert!(
		Clean_Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-std-map-collection"
		}),
		"{:?}",
		Clean_Outcome.Results
	);

	assert!(
		Clean_Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-generated-template-std-map"
		}),
		"{:?}",
		Clean_Outcome.Results
	);

	assert!(
		Clean_Outcome.Results.iter().any(|Each| {
			Each.Level == Report::Level::Pass
				&& Each.Check == "no-generated-std-map"
		}),
		"{:?}",
		Clean_Outcome.Results
	);

	let _ = std::fs::remove_dir_all(&Fixture);

	let _ = std::fs::remove_dir_all(&Clean);
}

use ::ValidateModel::{Options, Report};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::{
	Scratch::Fn as Scratch,
	Write_Fixture::Fn as Write_Fixture,
};
