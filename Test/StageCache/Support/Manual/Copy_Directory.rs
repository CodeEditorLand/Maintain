//! # Test::StageCache::Support::Manual::Copy_Directory: Recursively copy one fixture directory.

/// Recursively copy one fixture directory.
pub(crate) fn Fn(From: &Path, To: &Path) {
	std::fs::create_dir_all(To).expect("create copy directory");

	for Entry in std::fs::read_dir(From).expect("read source directory") {
		let Entry = Entry.expect("directory entry");

		let Target = To.join(Entry.file_name());

		if Entry.path().is_dir() {
			Copy_Directory(&Entry.path(), &Target);
		} else {
			Copy_File(&Entry.path(), &Target);
		}
	}
}

use std::path::Path;

use crate::Support::Manual::Copy_File::Fn as Copy_File;
