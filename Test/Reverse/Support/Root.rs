//! # Test::Reverse::Support::Root: The repository root (the Maintain package is `Element/Maintain`).

/// The repository root (the Maintain package is `Element/Maintain`).
pub(crate) fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

use std::{
	collections::BTreeSet,
	path::{Path, PathBuf},
};

use LibraryMaintain::{
	Codegen::Generator::Reverse as ReverseCodegen,
	Derive::Reverse,
};
