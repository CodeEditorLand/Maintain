//! # Test::Knowledge::Reconcile::Support::Root: A unique root for one test run.

/// A unique root for one test run.
pub(crate) fn Fn(Name:&str) -> PathBuf {
	TestSupport::Scratch::Dir::Fn("Maintain-Reconcile", Name)
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
