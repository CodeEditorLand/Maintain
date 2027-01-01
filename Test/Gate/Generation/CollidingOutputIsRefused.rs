//! # Test::Gate::Generation::CollidingOutputIsRefused: Two live rows writing one output are refused unless the overlap is report-mode allowlisted.

/// Two live rows writing one output are refused unless the overlap is
/// report-mode allowlisted.
#[test]
fn CollidingOutputIsRefused() {
	let Root = Runtime::Root::Fn::Fn().expect("Land root");

	let Output = String::from("Element/Synthetic/Output.rs");

	let Rows = vec![
		LibraryMaintain::Registry::Ledger::Row::LedgerRowRow {
			ID: String::from("Synthetic.Generator.A"),

			Status: String::from("Registered"),

			Outputs: vec![Output.clone()],

			..Default::default()
		},
		LibraryMaintain::Registry::Ledger::Row::LedgerRowRow {
			ID: String::from("Synthetic.Generator.B"),

			Status: String::from("Registered"),

			Outputs: vec![Output.clone()],

			..Default::default()
		},
	];

	let Colliding = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Schema: String::from("Land.Generation/1"),

		Generators: Rows.clone(),

		..Default::default()
	};

	let Error = LibraryMaintain::Gate::Generation::At::Generation_Collision_Check_At::Check(
		&Root,

		&Colliding,
	)
	.expect_err("two live producers of one output must be refused");

	assert!(
		Error.contains("two producers")
			&& Error.contains("Synthetic.Generator.A"),
		"unexpected refusal: {Error}"
	);

	let Allowlisted = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Overlaps: vec![Output],
		..Colliding
	};

	LibraryMaintain::Gate::Generation::At::Generation_Collision_Check_At::Check(
		&Root,

		&Allowlisted,
	)
	.expect("a report-mode overlap allowlist accepts the duplicate producer");
}
