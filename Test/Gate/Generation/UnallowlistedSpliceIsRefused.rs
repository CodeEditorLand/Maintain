//! # Test::Gate::Generation::UnallowlistedSpliceIsRefused: A splicing source outside SpliceAllow and an allowlist entry naming no generator source are refused.

/// A splicing source outside `SpliceAllow` and an allowlist entry naming no
/// generator source are refused.
#[test]
fn Fn() {
	let Root = Runtime::Root::Fn::Fn().expect("Land root");

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let Source = Ledger
		.SpliceAllow
		.first()
		.cloned()
		.expect("the live ledger allowlists at least one splicing source");

	let Row = Ledger
		.Generators
		.iter()
		.find(|Each| Each.Source == Source)
		.cloned()
		.expect("an allowlisted source names a registered generator row");

	let Unallowlisted = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Generators:vec![Row.clone()],

		SpliceAllow:Vec::new(),

		..Default::default()
	};

	let Error = LibraryMaintain::Gate::Generation::At::Generation_Splice_Check_At::Check(
		&Root,

		&Unallowlisted,
	)
	.expect_err("a splicing source outside SpliceAllow must be refused");

	assert!(
		Error.contains("only explicitly allowlisted sources may splice"),
		"unexpected refusal: {Error}"
	);

	let Allowlisted = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Generators:vec![Row],

		SpliceAllow:vec![Source],

		..Default::default()
	};

	LibraryMaintain::Gate::Generation::At::Generation_Splice_Check_At::Check(
		&Root,
		&Allowlisted,
	)
	.expect("an explicitly allowlisted splicing source passes");

	let Unknown = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		SpliceAllow:vec![String::from(
			"Element/Maintain/Source/NotAGenerator.rs",
		)],
		..Default::default()
	};

	let Error = LibraryMaintain::Gate::Generation::At::Generation_Splice_Check_At::Check(
		&Root,

		&Unknown,
	)
	.expect_err("an allowlist entry naming no generator source must be refused");

	assert!(
		Error.contains("names no registered generator source"),
		"unexpected refusal: {Error}"
	);
}
