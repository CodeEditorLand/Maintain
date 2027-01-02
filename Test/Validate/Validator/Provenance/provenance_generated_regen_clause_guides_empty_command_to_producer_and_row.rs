//! # Test::Validate::Validator::Provenance::provenance_generated_regen_clause_guides_empty_command_to_producer_and_row: Provenance generated regen clause guides empty command to producer and row.

/// Provenance generated regen clause guides empty command to producer and row.
#[test]
fn provenance_generated_regen_clause_guides_empty_command_to_producer_and_row() {

	use Check::Provenance::Regen_Clause;

	let Empty = Regen_Clause("Maintain Foo", "", "Maintain.Foo");

	assert!(Empty.contains("Maintain Foo"), "{Empty}");

	assert!(Empty.contains("Maintain.Foo"), "{Empty}");

	assert!(Empty.contains("declares no regeneration command"), "{Empty}");

	assert!(!Empty.contains("regenerate with ``"), "{Empty}");

	let Exact = Regen_Clause(
		"Maintain Foo",

		"cargo run -q -p Maintain -- Foo",

		"Maintain.Foo",
	);

	assert!(Exact.contains("cargo run -q -p Maintain -- Foo"), "{Exact}");

	assert!(Exact.contains("Maintain Foo"), "{Exact}");

	assert!(Exact.contains("Maintain.Foo"), "{Exact}");
}

use LibraryMaintain::Validate::Check;
