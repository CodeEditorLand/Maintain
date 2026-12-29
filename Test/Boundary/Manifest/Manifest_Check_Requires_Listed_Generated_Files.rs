//! # Test::Boundary::Manifest::Manifest_Check_Requires_Listed_Generated_Files: The emit-state check refuses missing listed files and unlisted generated

/// The emit-state check refuses missing listed files and unlisted generated
/// files, and accepts an exact emit state.
#[test]
fn Fn() {
	let Root = crate::Support::Temp_Root::Fn("manifest");

	let Wind = crate::Support::Write_Element::Fn(&Root, "Wind");

	let Generated = Wind.join("Configuration/Generated");

	std::fs::create_dir_all(&Generated).expect("create Generated");

	std::fs::write(Generated.join("Extra.rs"), "//! extra\n")
		.expect("write Extra.rs");

	let Tree = "Element/Wind/Configuration/Generated";

	crate::Support::Emit_State::Fn(&Root, &[(Tree, "Missing.rs")]);

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	let Summary = &Summaries[0];

	assert!(
		Summary.Manifests.iter().any(|Each| {
			Each.contains("typed emit state lists missing file Missing.rs")
		}),
		"{:?}",
		Summary.Manifests
	);

	assert!(
		Summary
			.Manifests
			.iter()
			.any(|Each| Each.contains("unlisted generated file Extra.rs")),
		"{:?}",
		Summary.Manifests
	);

	assert!(!Summary.Passed(), "{}", Summary.Detail());

	crate::Support::Emit_State::Fn(&Root, &[(Tree, "Extra.rs")]);

	let Clean = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert!(Clean[0].Passed(), "{}", Clean[0].Detail());

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
