//! # Build::Package::Tests::Support::Scratch::Write_File: write one fixture file under a base directory

/// Write one fixture file under a base directory, creating parent directories.
pub(crate) fn Fn(Base: &Path, Relative: &str, Bytes: &[u8]) {
	let Full = Base.join(Relative);

	if let Some(Parent) = Full.parent() {
		std::fs::create_dir_all(Parent).expect("create fixture parent");
	}

	std::fs::write(&Full, Bytes).expect("write fixture");
}

use std::path::Path;
