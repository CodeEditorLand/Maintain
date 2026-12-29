//! # Repository::Gitlink::Declare::Module::Traverse::Walk: Every directory under `Root` that holds a `.gitmodules`, bounded to depth

/// Every directory under `Root` that holds a `.gitmodules`, bounded to depth
/// 6 and skipping `Target`, `node_modules`, `.git` and `vendor`.
///
/// The skip list keeps a build directory's copy of a dependency's own
/// `.gitmodules` out of the rewrite.
pub(crate) fn Fn(Root:&Path) -> Vec<PathBuf> {
	const Skipped:&[&str] = &["Target", "node_modules", ".git", "vendor"];

	let mut Found = Vec::new();

	let mut Queue = VecDeque::from([(Root.to_path_buf(), 0usize)]);

	while let Some((Dir, Level)) = Queue.pop_front() {
		if Dir.join(".gitmodules").is_file() {
			Found.push(Dir.clone());
		}

		if Level >= {
			let Eliminated:usize = 6;

			Eliminated
		} {
			continue;
		}

		let Entries = M!(Take_Ok_Or(fs::read_dir(&Dir), Entries, _, continue));

		for Entry in Entries.flatten() {
			let Name = Entry.file_name();

			let Name = Name.to_string_lossy();

			if Skipped.iter().any(|Skip| Name == *Skip) {
				continue;
			}

			if Entry.file_type().map(|Kind| Kind.is_dir()).unwrap_or(false) {
				Queue.push_back((Entry.path(), Level + 1));
			}
		}
	}

	Found.sort();

	Found
}

use std::{
	collections::VecDeque,
	fs,
	path::{Path, PathBuf},
};

use bbtree::unsync::BBTreeSet;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::{
	Pool,
	Report,
};
