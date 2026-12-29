//! # Test::Knowledge::Reconcile::Support::WriteArtifact: Write the artifact and return the digest of its bytes.

/// Write the artifact and return the digest of its bytes.
pub(crate) fn Fn(Root:&Path) -> String {
	let Path = Root.join(crate::Config::Artifact::Const);

	std::fs::create_dir_all(
		Path.parent().expect("the artifact has a directory"),
	)
	.expect("the artifact directory is created");

	std::fs::write(&Path, crate::Config::Body::Const)
		.expect("the artifact is written");

	Digest::Type::Fn(crate::Config::Body::Const).Text().to_string()
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
