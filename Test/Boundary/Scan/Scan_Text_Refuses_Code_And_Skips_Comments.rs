//! # Test::Boundary::Scan::Scan_Text_Refuses_Code_And_Skips_Comments: A forbidden token is a hit in code and ignored in a comment.

/// A forbidden token is a hit in code and ignored in a comment.
#[test]
fn Scan_Text_Refuses_Code_And_Skips_Comments() {

	let Hits = Boundary::Scan::Scan_Text::Fn(
		"// Keys.json\nlet Path = \"Keys.json\";\n",
	);

	assert_eq!(Hits.len(), 1);

	assert_eq!(Hits[0].0, 2);
}

use std::path::Path;

use ::Boundary;
