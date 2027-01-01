//! # Test::Gate::Generation::BadProvenanceHeaderIsRefused: A generated output without its producer banner is refused.

/// A generated output without its producer banner is refused.
#[test]
fn BadProvenanceHeaderIsRefused() {

	let Root = Runtime::Root::Fn::Fn().expect("Land root");

	let Ledger = LibraryMaintain::Registry::Ledger::Fn();

	let (Generator_Row, Output) = Ledger
		.Generators
		.iter()
		.filter(|Each| Each.Status != "Retired")
		.find_map(|Each| {
			Each.Outputs.iter().find_map(|Output| {
				let Banner = !Output.contains('#')

					&& !Output.starts_with("Target/")

					&& !Output.contains("/Target/")

					&& !Output
						.starts_with(".config/land/generated/platform-freeze/")

					&& (Output.ends_with(".rs")
						|| Output.ends_with(".ts")
						|| Output.ends_with(".md"));

				if Banner && Root.join(Output).is_file() {
					Some(((*Each).clone(), Output.clone()))
				} else {
					None
				}
			})
		})
		.expect("a live generated code or markdown output exists");

	let Broken = LibraryMaintain::Registry::Ledger::Row::LedgerRowRow {
		Producer:String::from("Synthetic Producer"),

		Outputs:vec![Output],

		..Generator_Row
	};

	let Mutated = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Generators:vec![Broken],

		..Default::default()
	};

	let Error = LibraryMaintain::Gate::Generation::At::Generation_Provenance_Check_At::Check(
		&Root,

		&Mutated,
	)
	.expect_err("a generated output without its producer banner must be refused");

	assert!(
		Error.contains("Synthetic Producer")
			&& Error.contains("provenance header"),

		"unexpected refusal: {Error}"
	);

	let Restored = LibraryMaintain::Registry::Ledger::RegistryLedgerRow {
		Generators:vec![Generator_Row],

		..Default::default()
	};

	LibraryMaintain::Gate::Generation::At::Generation_Provenance_Check_At::Check(
		&Root,

		&Restored,
	)
	.expect("the unmutated row carries its producer banner");
}
