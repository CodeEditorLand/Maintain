//! # Test::Boundary::Support::Temp_Root: A unique temporary Land root for one synthetic Element test.

/// A unique temporary Land root for one synthetic Element test.
pub(crate) fn Fn(Tag:&str) -> PathBuf {

	let Stamp = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_nanos())
		.unwrap_or(0);

	let Root = std::env::temp_dir().join(format!(
		"Maintain-Boundary-{Tag}-{}-{Stamp}",

		std::process::id()
	));

	let _ = std::fs::remove_dir_all(&Root);

	std::fs::create_dir_all(&Root).expect("create temp root");

	Root
}

use std::path::{Path, PathBuf};

use LibraryMaintain::Boundary;
