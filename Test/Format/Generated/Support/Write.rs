//! # Test::Format::Generated::Support::Write: Write one fixture file, creating the directories it sits in.

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMaintain::Format::{
	Context::{Generated, Tree},
	Kind,
};

/// Write one fixture file, creating the directories it sits in.
pub(crate) fn Fn(Root:&Path, At:&str, Text:&str) {
	let Path = Root.join(At);

	match Path.parent() {
		Some(Parent) => {
			fs::create_dir_all(Parent)
				.expect("the fixture directory is created");
		},

		None => {},
	}

	fs::write(&Path, Text).expect("the fixture file is written");
}
