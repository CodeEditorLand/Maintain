//! # Test::Validate::Repository::only_names_split_trim_and_drop_empty_entries: Only names split trim and drop empty entries.

/// Only names split trim and drop empty entries.
#[test]
fn only_names_split_trim_and_drop_empty_entries() {

	let Options = Options::ValidateModelOptionsRow {
		Only:Some(vec![
			String::from(" derivations "),

			String::from("defines"),

			String::new(),
		]),
		..Options::ValidateModelOptionsRow::default()
	};

	assert_eq!(
		Options.Only_Names(),

		Some(vec![String::from("derivations"), String::from("defines")])
	);

	assert!(Options::ValidateModelOptionsRow::default().Only_Names().is_none());
}

use ::ValidateModel::Options;
