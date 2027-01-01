//! # Test::Gate::Generation::RetiredRowIsRefused: A discovered generator marked Retired is refused.

/// A discovered generator marked Retired is refused.
#[test]
fn RetiredRowIsRefused() {

	let Root = Runtime::Root::Fn::Fn().expect("Land root");

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Mutated = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Generators:Ledger
			.Generators
			.iter()
			.map(|Each| {
				let mut Row = (*Each).clone();

				if Row.ID == "Maintain.Codegen.Reverse" {
					Row.Status = String::from("Retired");
				}

				Row
			})
			.collect(),
		..Ledger
	};

	let Error = LibraryMaintain::Gate::Generation::At::Generation_Registry_Check_At::Check(
		&Root,

		&Mutated,
	)
	.expect_err("a retired discovered generator must be refused");

	assert!(
		Error.contains("Maintain.Codegen.Reverse") && Error.contains("Retired"),

		"unexpected refusal: {Error}"
	);
}
