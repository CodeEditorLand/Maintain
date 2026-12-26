//! # Test::Boundary::Support::Write_Element: Write a minimal declared Element tree and return its directory.

/// Write a minimal declared Element tree and return its directory.
pub(crate) fn Fn(Root:&Path, Name:&str) -> PathBuf {

	let Element = Root.join("Element").join(Name);

	std::fs::create_dir_all(Element.join("Configuration/Source"))
		.expect("create Element source");

	std::fs::write(
		Element.join("README.md"),

		format!(
			"# {Name}\n\n**Plane / Owner** - Product plane, owner `{Name}`.\n"
		),
	)
	.expect("write README");

	std::fs::write(
		Element.join("Cargo.toml"),

		format!("[package]\nname = \"{Name}\"\nversion = \"0.0.1\"\n"),
	)
	.expect("write Cargo.toml");

	Element
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
