//! # Format::Tests::Model::Show::Orders_And_Names_Every_Pass: Assert the show renderer prints all six passes once in fixed order with their CLI names, and every pass row classifies its dispatch.

/// Assert `Order::Const` holds every pass once in the fixed order, `Name`
/// answers the exact CLI spelling of every pass, and every row of the one pass
/// declaration classifies its native rule, external program and walk pairing.
#[test]
fn Orders_And_Names_Every_Pass() {
	let Passes = &*crate::Model::Show::Order::Const;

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

	assert!(
		crate::Kind::Validate::Fn(crate::Kind::Pass::Rows).is_ok(),
		"the one pass declaration validates"
	);

	for Pass in crate::Kind::FormatKindEnum::value_variants() {
		let Row = Pass.Row().expect("every pass has a declaration row");

		assert_eq!(Row.Kind, *Pass, "the row declares its own pass");

		let Cli = Pass
			.to_possible_value()
			.expect("every pass has a CLI name")
			.get_name()
			.to_string();

		assert_eq!(Row.Name, Cli.as_str(), "the row name is the clap value name");

		let Variant = format!("{:?}", Pass);

		assert_eq!(
			Row.Name,
			Variant.as_str(),
			"the row name is the variant spelling"
		);
	}

	let Native: Vec<&str> = Passes
		.iter()
		.filter_map(|Each| {
			Each.Row().and_then(|Row| match Row.Native {
				Some(_) => Some(Row.Name),

				None => None,
			})
		})
		.collect();

	assert_eq!(
		Native,
		vec!["Dos2Unix", "Markdown", "Prettier", "Rust"],
		"the native rules are declared on the four native passes"
	);

	let First: Vec<&str> = Passes
		.iter()
		.filter_map(|Each| {
			Each.Row().and_then(|Row| {
				match Row.Native.is_some() && Row.Native_Phase == 0 {
					true => Some(Row.Name),

					false => None,
				}
			})
		})
		.collect();

	assert_eq!(
		First,
		vec!["Dos2Unix"],
		"the line-ending pass runs in the first native phase"
	);

	let External: Vec<&str> = Passes
		.iter()
		.filter_map(|Each| {
			Each.Row().and_then(|Row| match Row.External {
				Some(_) => Some(Row.Name),

				None => None,
			})
		})
		.collect();

	assert_eq!(
		External,
		vec!["Shell", "Prettier", "Python", "Rust"],
		"the four external programs run in report order"
	);

	for Pass in Passes {
		let Row = Pass.Row().expect("every pass has a declaration row");

		match Pass {
			crate::Kind::FormatKindEnum::Dos2Unix => {
				assert_eq!(
					Row.Pairing,
					crate::Kind::Pass::Pairing::EveryFile,
					"the line-ending pass pairs with every file"
				);
			},

			crate::Kind::FormatKindEnum::Markdown => {
				assert_eq!(
					Row.Pairing,
					crate::Kind::Pass::Pairing::Beside(
						crate::Context::Dispatch::Owned::Markdown_Extensions
					),
					"the Markdown table pass pairs beside the two Markdown extensions"
				);
			},

			_ => {
				assert_eq!(
					Row.Pairing,
					crate::Kind::Pass::Pairing::Owned,
					"the other passes pair only with the extensions Dispatch owns"
				);
			},
		}
	}
}

use clap::ValueEnum;
