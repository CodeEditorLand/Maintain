//! # Contract::Families::Tests: pure schema and drift-pin tests for the remaining families
//!
//! ## Contract
//!
//! - Pure in-memory checks of the slice: every type is valid, uniquely named,
//!   belongs to a declared family, carries one pin and resolves every `Ref`;
//!   the shared pin checkers pass against the real upstream/Rust sources under
//!   the Land root; folding the slice into `Facts::Types()` yields one schema
//!   with no duplicate names; every extra input exists.
//!
//! ## Limits
//!
//! - Reads repository sources under the Land root (two levels above
//!   `CARGO_MANIFEST_DIR` of the Maintain crate); never writes artifacts.

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;

use super::{
	super::{Facts, Model::Type_Def},
	Definition,
	Fold,
};

fn Land_Root() -> PathBuf {

	if let Some(Root) = Hosted::Environment::Read::OS("LAND_ROOT") {
		return PathBuf::from(Root);
	}

	PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.ancestors()
		.nth(2)
		.map(Path::to_path_buf)
		.unwrap_or_else(|| PathBuf::from("."))
}

#[test]
fn Schema_Is_Valid_And_Covers_Every_Declared_Family() {

	let Types = Definition::Types();

	assert!(!Types.is_empty(), "family definitions are declared");

	assert!(Types.iter().any(|Each| !Each.Pins.is_empty()));

	assert!(Facts::Validate_Schema(&Types).is_empty());

	let Families = Definition::Families();

	assert!(!Families.is_empty(), "families are declared");

	let Declared:BBTreeSet<&str> = Families.iter().copied().collect();

	let Used:BBTreeSet<&str> =
		Types.iter().map(|Each| Each.Contract.as_str()).collect();

	assert_eq!(Declared, Used);

	let Names:BBTreeSet<&str> =
		Types.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Names.len(), Types.len());

	assert!(Types.iter().all(|Each| {
		Each.Kind == "struct"
			&& !Each.Fields.is_empty()

			&& (Each.Contract == "Output" || Each.Pins.len() == 1)

			&& !Each.Doc.is_empty()
	}));

	assert!(
		Types
			.iter()
			.all(|Each| { Each.Contract != "Output" || Each.Pins.is_empty() })
	);
}

#[test]
fn Pins_Pass_Against_Upstream_And_Rust_Producers() {

	let Root = Land_Root();

	let Report = Fold::Validate(&Root);

	assert!(
		Report.Problems.is_empty(),

		"remaining-family pins must pass: {:#?}",

		Report.Problems
	);

	assert!(!Report.Checks.is_empty(), "pins are checked");

	assert!(Report.Checks.iter().all(|Each| Each.Level == "pass"));

	assert_eq!(Report.Checks.len(), Report.Pins, "every pin yields one check");

	assert_eq!(Report.Digest.len(), 64);
}

#[test]
fn Fold_Appends_One_Schema_Without_Duplicates() {

	let mut Slice:Vec<Type_Def> = Vec::new();

	Fold::Fold(&mut Slice);

	assert!(!Slice.is_empty(), "family slice is folded");

	let Types:Vec<Type_Def> = Facts::Types();

	assert!(!Types.is_empty(), "facts types are declared");

	assert!(Facts::Validate_Schema(&Types).is_empty());

	let Names:BBTreeSet<&str> =
		Types.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Names.len(), Types.len());

	assert!(
		Slice
			.iter()
			.all(|Each| Types.iter().any(|Type| Type.Name == Each.Name))
	);
}

#[test]
fn Extra_Inputs_Exist_And_Are_Not_Already_Pinned() {

	let Root = Land_Root();

	let Existing:BBTreeSet<&str> = Facts::Inputs.iter().copied().collect();

	let Extra = Fold::Inputs();

	assert!(!Extra.is_empty());

	for Relative in Extra {
		assert!(
			Root.join(Relative).is_file(),

			"missing authoritative input {Relative}"
		);

		assert!(
			!Existing.contains(Relative),

			"duplicate authoritative input {Relative}"
		);
	}

	assert_eq!(
		Extra.iter().copied().collect::<BBTreeSet<_>>().len(),

		Extra.len()
	);
}
