//! # Test::Knowledge::Reconcile::Support::Projection: The projection string a receipt must carry for the Plan under `Root`.

use std::path::{Path, PathBuf};

use LibraryMaintain::{
	Identity::{Digest, Profile},
	Knowledge::{Database, Export, Reader, Reconcile, Record, Scope},
};
use Tabular::Table;

/// The projection string a receipt must carry for the Plan under `Root`.
pub(crate) fn Fn(Root:&Path) -> String {
	Reconcile::Projection(Root).expect("the projection is computable")
}
