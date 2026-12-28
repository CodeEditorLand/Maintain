//! # Test::Knowledge::FixtureEnvironment::Poison::Poison_Table: Every poison row meets its expected outcome in its direction.

/// Every poison row meets its expected outcome in its direction.
#[test]
fn Fn() {

	if !crate::Support::Store::Fn().exists() {
		println!("NotEvaluated: store missing");

		return;
	}

	let Rows = Environment::Poison::Table::Poison_Table::Fn(
		&crate::Support::Store::Fn(),

		&crate::Support::Source::Fn(),
	);

	assert!(!Rows.is_empty(), "the poison table has rows");

	assert!(
		Rows.iter().filter(|(_, Kind, _)| Kind == "semantic").count() > 0,

		"the table has semantic poisons"
	);

	assert!(
		Rows.iter().filter(|(_, Kind, _)| Kind == "cosmetic").count() > 0,

		"the table has cosmetic poisons"
	);

	for (Name, Kind, Passed) in &Rows {
		assert!(
			*Passed,
			"{Kind} poison `{Name}` did not meet its expected outcome"
		);
	}
}

use std::path::PathBuf;

use LibraryMaintain::Fixture::Environment;
