//! # Test::Boundary::Boundary::Excluded_Elements_Are_Skipped: Workspace-excluded Element research assets are skipped while real Elements stay audited.

/// Workspace-excluded Element research assets are skipped while real Elements
/// stay audited.
#[test]
fn Fn() {
	let Root = crate::Support::Temp_Root::Fn("excluded");

	std::fs::write(
		Root.join("Cargo.toml"),
		"[workspace]\nmembers = []\nexclude = [\"Element/Water\"]\n",
	)
	.expect("write workspace manifest");

	let _Air = crate::Support::Write_Element::Fn(&Root, "Air");

	let Water = crate::Support::Write_Element::Fn(&Root, "Water");

	std::fs::write(
		Water.join("Configuration/Source/Library.rs"),
		"pub use Hosted::File;\n",
	)
	.expect("write forbidden cross-plane Water facade");

	let Summaries = Boundary::Elements::Fn(&Root).expect("elements audit");

	assert_eq!(Summaries.len(), 1, "only the workspace Element is audited");

	assert_eq!(Summaries[0].Name.as_str(), "Air");

	assert!(Summaries[0].Passed(), "{}", Summaries[0].Detail());

	let Detail =
		Boundary::Check::Check_Elements::Fn(&Root).expect("elements boundary");

	assert!(Detail.contains("1 Elements audited"), "{Detail}");

	let _ = std::fs::remove_dir_all(&Root);
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
