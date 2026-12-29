//! # Test::Gate::Generation::DuplicateRowIsRefused: A generator row declared twice is refused.

/// A generator row declared twice is refused.
#[test]
fn Fn() {
	let Root = LibraryMaintain::Runtime::Root::Fn::Fn().expect("Land root");

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Mutated = LibraryMaintain::Registry::Ledger::Struct {
		Generators:{
			let mut Generators = Ledger.Generators.clone();

			let Duplicate = Generators[0].clone();

			Generators.push(Duplicate);

			Generators
		},
		..Ledger
	};

	let Error = LibraryMaintain::Gate::Generation::At::Generation_Registry_Check_At::Check(
		&Root,
		&Mutated,
	)
	.expect_err("a duplicate generator row must be refused");

	assert!(
		Error.contains("declared twice"),
		"unexpected refusal: {Error}"
	);
}
