//! # Test::Gate::Generation::StaleRowIsRefused: A registered row that no discovery finds is refused.

/// A registered row that no discovery finds is refused.
#[test]
fn StaleRowIsRefused() {

	let Root = Runtime::Root::Fn::Fn().expect("Land root");

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Source = Ledger
		.Generators
		.iter()
		.find(|Each| Each.ID == "Maintain.Codegen.Reverse")
		.cloned()
		.expect("Maintain.Codegen.Reverse ledger row");

	let Mutated = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Generators:{
			let mut Generators = Ledger.Generators.clone();

			let mut Stale = Source;

			Stale.ID = String::from("Maintain.Codegen.SyntheticStale");

			Generators.push(Stale);

			Generators
		},
		..Ledger
	};

	let Error = LibraryMaintain::Gate::Generation::At::Generation_Registry_Check_At::Check(
		&Root,

		&Mutated,
	)
	.expect_err("a stale registered generator row must be refused");

	assert!(
		Error.contains("Maintain.Codegen.SyntheticStale")
			&& Error.contains("stale"),

		"unexpected refusal: {Error}"
	);
}
