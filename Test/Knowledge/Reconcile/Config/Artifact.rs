//! # Test::Knowledge::Reconcile::Config::Artifact: The artifact every receipt in these fixtures names, relative to the root.

/// The artifact every receipt in these fixtures names, relative to the root.
pub(crate) const Const:&str = "Target/Knowledge/Plan/IPCStat.ts";

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
