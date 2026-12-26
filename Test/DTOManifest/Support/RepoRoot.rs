//! # Test::DTOManifest::Support::RepoRoot: The repository root, two levels above `Element/Maintain`.

/// The repository root, two levels above `Element/Maintain`.
pub(crate) fn Fn() -> PathBuf {

	PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::DTO;
