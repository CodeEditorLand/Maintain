//! # Test::Format::Generated::Support::Fixture: The fixture tree, written under the system temporary directory.

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMaintain::Format::{
	Context::{Generated, Tree},
	Kind,
};

/// The fixture tree, written under the system temporary directory.
pub(crate) fn Fn(Name:&str) -> PathBuf {
	let Root = std::env::temp_dir().join(format!(
		"Maintain-Format-Generated-{}-{}",
		Name,
		std::process::id()
	));

	let _ = fs::remove_dir_all(&Root);

	crate::Support::Write::Fn(
		&Root,
		"Model/Changes.md",
		&format!("{}\n\n# Land\n", crate::Config::Model::Const),
	);

	crate::Support::Write::Fn(
		&Root,
		"Model/Handwritten.md",
		"# Handwritten\n\nA note a reader wrote.\n",
	);

	crate::Support::Write::Fn(
		&Root,
		"Codegen/Routes.rs",
		&format!("{}\n\npub fn Fn() {{}}\n", crate::Config::Routes::Const),
	);

	crate::Support::Write::Fn(&Root, "Module.rs", "pub fn Fn() {}\n");

	crate::Support::Write::Fn(&Root, "Script/Up.sh", "#!/bin/sh\necho up\n");

	let mut Header = String::new();

	for Index in 0..16 {
		let _ = write!(
			Header,
			"//! - `MUST` line {Index}: a documented contract sentence that \
			 pushes the stamp past 512 bytes.\n"
		);
	}

	crate::Support::Write::Fn(
		&Root,
		"Surface/Views.rs",
		&format!(
			"{}{}\n\npub fn Fn() {{}}\n",
			Header,
			crate::Config::Surface::Const
		),
	);

	crate::Support::Write::Fn(
		&Root,
		"Emit/Module.md",
		&format!(
			"{}```rust\npub fn Fn() {{}}\n```\n{}\n",
			Header,
			crate::Config::Model::Const
		),
	);

	Root
}

use std::fmt::Write as _;
