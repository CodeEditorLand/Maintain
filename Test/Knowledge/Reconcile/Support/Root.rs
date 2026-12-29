//! # Test::Knowledge::Reconcile::Support::Root: A unique root for one test run.

/// A unique root for one test run.
pub(crate) fn Fn(Name:&str) -> PathBuf {
	std::env::temp_dir()
		.join(format!("Maintain-Reconcile-{}-{Name}", std::process::id()))
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
