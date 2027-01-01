//! # Test::Format::Generated::Cases::ClaimsAStampPastTheFirst512Bytes: A long documented header pushes both stamps past the first 512 bytes.

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Format::{
	Context::{Generated, Tree},
	Kind,
};

/// A long documented header pushes both stamps past the first 512 bytes.
#[test]
fn ClaimsAStampPastTheFirst512Bytes() {
	let Root = crate::Support::Fixture::Fn("Documented");

	let Tile = Root.join("Surface/Views.rs");

	let Asset = Root.join("Emit/Module.md");

	for At in [&Tile, &Asset] {
		assert!(
			fs::read_to_string(At)
				.expect("the fixture file is read")
				.to_ascii_lowercase()
				.find("do not edit")
				.expect("the fixture carries a refusal")
				> 512,
			"the fixture's stamp lies past the first 512 bytes"
		);

		assert!(Generated::Fn(At), "a stamp past 512 bytes is still claimed");
	}

	let Targets = Tree::Fn(&Root).expect("the fixture is walked");

	let Paths:Vec<String> =
		Targets.iter().map(|Each| crate::Support::Relative::Fn(&Root, &Each.Path)).collect();

	assert!(
		!Paths.iter().any(|Each| Each == "Surface/Views.rs"),
		"a generated Rust tile with a long header is not a target"
	);

	assert!(
		!Paths.iter().any(|Each| Each == "Emit/Module.md"),
		"a fenced Markdown asset with a long header is not a target"
	);

	let _ = fs::remove_dir_all(&Root);
}
