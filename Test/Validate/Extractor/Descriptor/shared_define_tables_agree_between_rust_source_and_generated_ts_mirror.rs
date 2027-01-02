//! # Test::Validate::Extractor::Descriptor::shared_define_tables_agree_between_rust_source_and_generated_ts_mirror: Shared define tables agree between Rust source and generated TypeScript mirror.

/// Shared define tables agree between Rust source and generated TypeScript
/// mirror.
#[test]
fn shared_define_tables_agree_between_rust_source_and_generated_ts_mirror() {
	let LandRoot =
		std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");

	let Rust_Entries = Parse::Define::Extract_Rust_Define_Table::Fn(
		&Read(
			"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
		),
		"Element/Common/Configuration/Source/Runtime/Build/Define/Table.rs",
		&LandRoot,
	)
	.expect("syn parses Rust table");

	let Ts_Entries = Parse::Define::Extract_Define_Table::Fn(&Read(
		"Element/Wind/Source/Configuration/Defines.ts",
	))
	.expect("OXC parses Defines.ts");

	assert!(!Rust_Entries.is_empty(), "Rust define table is non-empty");

	assert!(!Ts_Entries.is_empty(), "TS define table is non-empty");

	let Rust_Map: BBTreeMap<&str, &Parse::Define::Define_Row::Struct> =
		Rust_Entries.iter().map(|Each| (Each.Define.as_str(), Each)).collect();

	for Entry in &Ts_Entries {
		let Rust_Row =
			Rust_Map.get(Entry.Define.as_str()).unwrap_or_else(|| {
				panic!("define {} missing from Rust table", Entry.Define)
			});

		assert_eq!(Rust_Row.Environment, Entry.Environment, "{}", Entry.Define);

		assert_eq!(Rust_Row.Default, Entry.Default, "{}", Entry.Define);

		assert_eq!(Rust_Row.Kind, Entry.Kind, "{}", Entry.Define);
	}

	for Entry in &Rust_Entries {
		assert!(
			Ts_Entries.iter().any(|Each| Each.Define == Entry.Define),
			"define {} missing from TS mirror",
			Entry.Define
		);
	}
}

use bbtree::unsync::BBTreeMap;
use ::ValidateModel::Parse;

use crate::Support::Core::Read::Fn as Read;
