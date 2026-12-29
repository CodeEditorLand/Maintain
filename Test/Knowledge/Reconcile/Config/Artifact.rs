//! # Test::Knowledge::Reconcile::Config::Artifact: The artifact every receipt in these fixtures names, relative to the root.

/// The artifact every receipt in these fixtures names, relative to the root.
pub(crate) const Const:&str = "Target/Knowledge/Plan/IPCStat.ts";

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
