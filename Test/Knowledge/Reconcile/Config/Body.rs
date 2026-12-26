//! # Test::Knowledge::Reconcile::Config::Body: The bytes that artifact holds.

/// The bytes that artifact holds.
pub(crate) const Const:&[u8] = b"export const stat = 1;\n";

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};

use LibraryMaintain::Knowledge::{
	Database,
	Export,
	Reader,
	Reconcile,
	Record,
	Scope,
};

use Tabular::Storage::Table;
