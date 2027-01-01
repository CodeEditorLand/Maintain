//! # Format::Exclusion::Tests: negative controls for the exclusion descriptor invariants

use super::{
	Model::{Group, Rule},
	Validate,
};

fn Rule(Name: &'static str, Vendored: bool) -> Rule {
	Rule {
		Name,

		Group: Group::Vendored,

		Prettier: &["Target/"],

		Rustfmt: &[],

		Files_Exclude: &[],

		Watcher_Exclude: &[],

		Search_Exclude: &[],

		Format_Files: &[],

		Excluded_Folder: &[],

		Prune: &[],

		Suffix: &[],

		Vendored,
	}
}

#[test]
fn Exclusion_Validate_Accepts_Authored_Descriptor() {
	assert!(
		Validate::Fn().is_ok(),
		"the authored exclusion descriptor validates"
	);
}

#[test]
fn Exclusion_Validate_Refuses_Empty_Rule_Name() {
	assert!(
		Validate::Check(&[Rule("", true)]).is_err(),
		"an empty rule name is refused"
	);
}

#[test]
fn Exclusion_Validate_Refuses_Duplicate_Rule_Name() {
	assert!(
		Validate::Check(&[Rule("same", true), Rule("same", false)]).is_err(),
		"a duplicate rule name is refused"
	);
}

#[test]
fn Exclusion_Validate_Refuses_Rule_Without_Projection() {
	let Empty = Rule {
		Name: "empty",

		Group: Group::Vendored,

		Prettier: &[],

		Rustfmt: &[],

		Files_Exclude: &[],

		Watcher_Exclude: &[],

		Search_Exclude: &[],

		Format_Files: &[],

		Excluded_Folder: &[],

		Prune: &[],

		Suffix: &[],

		Vendored: false,
	};

	assert!(
		Validate::Check(&[Empty]).is_err(),
		"a rule projecting nothing is refused"
	);
}

#[test]
fn Exclusion_Validate_Refuses_Duplicate_Prettier_Pattern() {
	assert!(
		Validate::Check(&[Rule("one", true), Rule("two", false)]).is_err(),
		"a duplicate prettier pattern is refused"
	);
}

#[test]
fn Exclusion_Validate_Refuses_Invalid_Format_Files_Fragment() {
	let Invalid =
		Rule { Format_Files: &["a,b"], ..Rule("invalid-format", true) };

	assert!(
		Validate::Check(&[Invalid]).is_err(),
		"a formatFiles fragment with a comma is refused"
	);
}

#[test]
fn Exclusion_Validate_Refuses_Missing_Vendored_Rule() {
	assert!(
		Validate::Check(&[Rule("plain", false)]).is_err(),
		"a descriptor without exactly one vendored rule is refused"
	);
}
