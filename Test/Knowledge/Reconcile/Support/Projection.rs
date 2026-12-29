//! # Test::Knowledge::Reconcile::Support::Projection: The projection string a receipt must carry for the Plan under `Root`.

/// The projection string a receipt must carry for the Plan under `Root`.
pub(crate) fn Fn(Root:&Path) -> String {
	Reconcile::Projection::Fn(Root).expect("the projection is computable")
}

use std::path::{Path, PathBuf};

use Identity::{Digest, Profile};
use LibraryMaintain::Knowledge::{Reader, Reconcile};
use ::Knowledge::{Database, Export, Record, Scope};
use Tabular::Storage::Table;
