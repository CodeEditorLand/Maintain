//! # Test::Knowledge::Reconcile::Config::Artifact: The artifact every receipt in these fixtures names, relative to the root.

use std::path::{Path, PathBuf};

use LibraryMaintain::{
	Identity::{Digest, Profile},
	Knowledge::{Database, Export, Reader, Reconcile, Record, Scope},
};
use Tabular::Table;

/// The artifact every receipt in these fixtures names, relative to the root.
pub(crate) const Const:&str = "Target/Knowledge/Plan/IPCStat.ts";
