//! # Test::Gate::Generation::MissingRowIsRefused: A discovered generator with no registry row is refused.

/// A discovered generator with no registry row is refused.
#[test]
fn MissingRowIsRefused() {

	let Root = Runtime::Root::Fn::Fn().expect("Land root");

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Mutated = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Generators:Ledger
			.Generators
			.iter()
			.filter(|Each| Each.ID != "Maintain.Codegen.Reverse")
			.cloned()
			.collect(),
		..Ledger
	};

	let Error = LibraryMaintain::Gate::Generation::At::Generation_Registry_Check_At::Check(
		&Root,

		&Mutated,
	)
	.expect_err("a missing discovered generator row must be refused");

	assert!(
		Error.contains("Maintain.Codegen.Reverse")
			&& Error.contains("registry rows"),

		"unexpected refusal: {Error}"
	);
}
