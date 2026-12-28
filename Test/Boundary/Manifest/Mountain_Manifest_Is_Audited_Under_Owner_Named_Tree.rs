//! # Test::Boundary::Manifest::Mountain_Manifest_Is_Audited_Under_Owner_Named_Tree: Mountain's manifest is audited under its owner-named Water tree, not the

/// Mountain's manifest is audited under its owner-named Water tree, not the
/// bare `Configuration/Generated` root.
#[test]
fn Fn() {

	let Root = crate::Support::Temp_Root::Fn("mountain-manifest");

	let Mountain = crate::Support::Write_Element::Fn(&Root, "Mountain");

	let Generated = Mountain.join("Configuration/Generated/Water");

	std::fs::create_dir_all(&Generated).expect("create Generated/Water");

	std::fs::write(Generated.join("Extra.rs"), "//! extra\n")
		.expect("write Extra.rs");

	std::fs::write(
		Generated.join(".Water_Emit.json"),

		"{\"files\":[\"Extra.rs\"]}\n",
	)
	.expect("write manifest");

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert!(Summaries[0].Passed(), "{}", Summaries[0].Detail());

	std::fs::write(
		Mountain.join("Configuration/Generated/.Water_Emit.json"),

		"{\"files\":[\"Missing.rs\"]}\n",
	)
	.expect("write stray manifest");

	let Stray = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert!(
		Stray[0].Passed(),

		"a bare Configuration/Generated manifest is not Mountain's: {}",

		Stray[0].Detail()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
