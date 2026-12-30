//! # Test::Knowledge::Reconcile::Support::Projection: The projection string a receipt must carry for the Plan under `Root`.

/// The projection string a receipt must carry for the Plan under `Root`.
pub(crate) fn Fn(Root:&Path) -> String {
	Reconcile::Projection::Fn(Root).expect("the projection is computable")
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use ::Knowledge::{Database, Export, Reader, Record, Scope};
use LibraryMaintain::Knowledge::Reconcile;
use Tabular::Storage::Table;
