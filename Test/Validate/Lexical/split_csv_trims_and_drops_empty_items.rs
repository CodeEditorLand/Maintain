//! # Test::Validate::Lexical::split_csv_trims_and_drops_empty_items: Split CSV trims and drops empty items.

/// Split CSV trims and drops empty items.
#[test]
fn split_csv_trims_and_drops_empty_items() {
	assert_eq!(Parse::TOML::Split_Csv::Fn(" A, B ,,C "), vec!["A", "B", "C"]);

	assert!(Parse::TOML::Split_Csv::Fn("").is_empty());
}

use ::ValidateModel::Parse;
