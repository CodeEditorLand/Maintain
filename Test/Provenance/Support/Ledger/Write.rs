//! # Test::Provenance::Support::Ledger::Write: write one scratch fixture file through the shared scratch writer.

/// Write one scratch fixture file through the shared scratch writer.
pub(crate) fn Fn(Path: &Path, Text: &str) {
	let Parent = Path.parent().expect("parent directory");

	let Name = Path.file_name().expect("file name").to_string_lossy();

	TestSupport::Scratch::Write::Fn(Parent, &Name, Text);
}

use std::path::Path;
