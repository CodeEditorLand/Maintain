//! # Test::Validate::Repository::sample_bounds_the_number_of_shown_items: Sample bounds the number of shown items.

/// Sample bounds the number of shown items.
#[test]
fn sample_bounds_the_number_of_shown_items() {

	let Items = vec![
		String::from("a"),

		String::from("b"),

		String::from("c"),

		String::from("d"),
	];

	assert_eq!(Repository::Sample(&Items, 2), "a; b; … (+2 more)");

	assert_eq!(Repository::Sample(&Items[..1], 2), "a");
}

use ::ValidateModel::Repository;
