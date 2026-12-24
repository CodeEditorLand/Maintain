//! # Test::Knowledge::Reconcile::Support::Root: A unique root for one test run.

use std::path::{Path, PathBuf};

use LibraryMaintain::{
	Identity::{Digest, Profile},
	Knowledge::{Database, Export, Reader, Reconcile, Record, Scope},
};
use Tabular::Table;

/// A unique root for one test run.
pub(crate) fn Fn(Name:&str) -> PathBuf {
	std::env::temp_dir()
		.join(format!("Maintain-Reconcile-{}-{Name}", std::process::id()))
}
