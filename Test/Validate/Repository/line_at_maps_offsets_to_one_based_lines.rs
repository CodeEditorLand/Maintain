//! # Test::Validate::Repository::line_at_maps_offsets_to_one_based_lines: Line at maps offsets to one based lines.

/// Line at maps offsets to one based lines.
#[test]
fn line_at_maps_offsets_to_one_based_lines() {

	let Text = "one\ntwo\nthree";

	assert_eq!(Repository::Line_At(Text, 0), 1);

	assert_eq!(Repository::Line_At(Text, 4), 2);

	assert_eq!(Repository::Line_At(Text, Text.len()), 3);
}

use ::ValidateModel::Repository;
