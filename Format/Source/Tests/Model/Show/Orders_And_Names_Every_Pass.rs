//! # Format::Tests::Model::Show::Orders_And_Names_Every_Pass: Assert the show renderer prints all six passes once in fixed order with their CLI names.

/// Assert `Order::Const` holds every pass once in the fixed order and `Name`
/// answers the exact CLI spelling of every pass.
#[test]
fn Orders_And_Names_Every_Pass() {
	let Passes = crate::Model::Show::Order::Const;

	assert_eq!(Passes.len(), 6, "the show renderer counts six passes");

	let Names: Vec<String> =
		Passes.iter().map(crate::Model::Show::Name::Fn).collect();

	assert_eq!(
		Names,
		vec![
			String::from("Dos2Unix"),
			String::from("Shell"),
			String::from("Markdown"),
			String::from("Prettier"),
			String::from("Python"),
			String::from("Rust"),
		],
		"the show renderer uses the fixed pass order and the CLI names"
	);

	for (Index, Pass) in Passes.iter().enumerate() {
		assert!(
			!Passes[..Index].contains(Pass),
			"every pass appears once in the order"
		);
	}

	let Expected: Vec<String> = crate::Kind::FormatKindEnum::value_variants()
		.iter()
		.map(|Pass| {
			Pass.to_possible_value()
				.expect("every pass has a CLI name")
				.get_name()
				.to_string()
		})
		.collect();

	let mut Sorted_Actual = Names.clone();

	Sorted_Actual.sort();

	let mut Sorted_Expected = Expected;

	Sorted_Expected.sort();

	assert_eq!(
		Sorted_Actual, Sorted_Expected,
		"the show names are exactly the CLI names of every pass"
	);
}

use clap::ValueEnum;
