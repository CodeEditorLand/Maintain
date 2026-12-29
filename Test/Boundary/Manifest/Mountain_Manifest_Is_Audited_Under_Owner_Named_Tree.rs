//! # Test::Boundary::Manifest::Mountain_Manifest_Is_Audited_Under_Owner_Named_Tree: Mountain's typed emit state is audited under its owner-named Water tree, not the

/// Mountain's typed emit state is audited under its owner-named Water tree,
/// not the bare `Configuration/Generated` root.
#[test]
fn Fn() {
	let Root = crate::Support::Temp_Root::Fn("mountain-manifest");

	let Mountain = crate::Support::Write_Element::Fn(&Root, "Mountain");

	let Generated = Mountain.join("Configuration/Generated/Water");

	std::fs::create_dir_all(&Generated).expect("create Generated/Water");

	std::fs::write(Generated.join("Extra.rs"), "//! extra\n")
		.expect("write Extra.rs");

	let Water_Tree = "Element/Mountain/Configuration/Generated/Water";

	crate::Support::Emit_State::Fn(&Root, &[(Water_Tree, "Extra.rs")]);

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert!(Summaries[0].Passed(), "{}", Summaries[0].Detail());

	crate::Support::Emit_State::Fn(
		&Root,
		&[
			(Water_Tree, "Extra.rs"),
			("Element/Mountain/Configuration/Generated", "Missing.rs"),
		],
	);

	let Stray = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert!(
		Stray[0].Passed(),
		"a bare Configuration/Generated emit state is not Mountain's: {}",
		Stray[0].Detail()
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
