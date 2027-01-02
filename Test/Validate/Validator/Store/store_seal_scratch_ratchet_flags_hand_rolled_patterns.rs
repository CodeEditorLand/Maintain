//! # Test::Validate::Validator::Store::store_seal_scratch_ratchet_flags_hand_rolled_patterns: Store seal scratch ratchet flags hand rolled patterns.

/// Store seal scratch ratchet flags hand rolled patterns.
#[test]
fn store_seal_scratch_ratchet_flags_hand_rolled_patterns() {

	use Check::Store_Seal_Scratch::Run;

	let Fixture = Scratch("store-seal-scratch");

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/FieldLoop.rs",

		"pub fn Check(Fields:&[(&str, &str)]) -> Result<(), String> {\n\tfor (Field, Value) in Fields {\n\t\tif Field.is_empty() { return Err(Value.to_string()); }\n\t}\n\tOk(())\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Compare.rs",

		"pub fn Check(Stored:&str, Computed:&str) -> bool {\n\tStored != Computed\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Digest.rs",

		"pub fn Digest(Rows:&[&str]) -> String {\n\tModel::Digest_Of(&format!(\"{}\", Rows.len()))\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Lookup.rs",

		"pub fn Lookup(Store:&std::path::Path, ID:&str) -> bool {\n\tS!(crate::Foundation::Family::Has_Row(Store, ID))\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Foundation/Seal.rs",

		"pub fn Check(Stored:&str, Computed:&str) -> bool {\n\tStored != Computed\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Source/Documentation.rs",

		"//! The canonical code writes `for (Field, Value) in`, `!= Computed`,\n//! `Model::Digest_Of(&format!` and `S!(crate::Foundation::Family::Has_Row`.\npub fn Clean() -> bool { true }\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Test/Scratch.rs",

		"pub fn Dir() -> std::path::PathBuf {\n\tstd::env::temp_dir().join(\"probe\")\n}\n",
	);

	Write_Fixture(
		&Fixture,

		"Substrate/Store/Test/Support/Shared/Scratch.rs",

		"pub fn Dir() -> std::path::PathBuf {\n\tstd::env::temp_dir().join(\"probe\")\n}\n",
	);

	let Validate_Options = Options::ValidateModelOptionsRow {
		Root:Some(Fixture.clone()),

		..Options::ValidateModelOptionsRow::default()
	};

	let Outcome = Run(&Validate_Options);

	let Errors:Vec<&str> = Outcome
		.Results
		.iter()
		.filter(|Each| Each.Level == Report::Level::Error)
		.map(|Each| Each.Detail.as_str())
		.collect();

	for Name in [
		"Substrate/Store/Source/FieldLoop.rs",

		"Substrate/Store/Source/Compare.rs",

		"Substrate/Store/Source/Digest.rs",

		"Substrate/Store/Source/Lookup.rs",

		"Substrate/Store/Test/Scratch.rs",
	] {
		assert!(
			Errors.iter().any(|Detail| Detail.contains(Name)),

			"missing finding for {Name}: {Errors:?}"
		);
	}

	for Name in [
		"Substrate/Store/Source/Foundation/Seal.rs",

		"Substrate/Store/Source/Documentation.rs",

		"Substrate/Store/Test/Support/Shared/Scratch.rs",
	] {
		assert!(
			!Errors.iter().any(|Detail| Detail.contains(Name)),

			"unexpected finding for {Name}: {Errors:?}"
		);
	}

	let _ = std::fs::remove_dir_all(&Fixture);
}

use ::ValidateModel::{
	Options,
	Report,
};
use LibraryMaintain::Validate::Check;

use crate::Support::Fixture::Scratch::Fn as Scratch;
use crate::Support::Fixture::Write_Fixture::Fn as Write_Fixture;
