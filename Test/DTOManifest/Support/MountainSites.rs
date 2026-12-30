//! # Test::DTOManifest::Support::MountainSites: Read every `(Path, Struct)` serde derive site under Mountain's Source tree.

/// Read every `(Path, Struct)` serde derive site under Mountain's Source tree.
pub(crate) fn Fn(Root:&Path) -> Vec<(String, String)> {
	DTO::Derive::Surface::Mountain_Sites::Fn(Root)
}

use std::path::{Path, PathBuf};

use DeriveDTO::DTO;
