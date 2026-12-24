//! # Test::RelayTable::Support::Root: The repository root of the Maintain package.

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use LibraryMaintain::Derive::Relay;

/// The repository root of the Maintain package.
pub(crate) fn Fn() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }
