//! # Test::Knowledge::Reconcile::Config::Body: The bytes that artifact holds.

/// The bytes that artifact holds.
pub(crate) const Const:&[u8] = b"export const stat = 1;\n";

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
