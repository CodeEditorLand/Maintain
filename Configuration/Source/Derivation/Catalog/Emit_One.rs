//! # Derivation::Catalog::Emit_One: emit one registered domain by id
//!
//! ## Contract
//!
//! - `Fn(ID, Machine, Root) -> Option<Result<Vec<Emitted>, Error>>`: `None` when the id is not registered, otherwise runs the row `Emit` behavior.
//!
//! ## Limits
//!
//! - Delegates lookup to `Find` and emission to the row behavior.

/// Emit one registered domain by id; `None` when the id is not registered.
pub fn Fn(
	ID: &str,

	Machine: &Machine,

	Root: &Path,
) -> Option<Result<Vec<Emitted>, Error>> {
	Find(ID).map(|Entry| (Entry.Emit)(Machine, Root))
}

use std::path::Path;

use Hosted::Derivation::{Emitted, Error, Machine};

use super::Find::Fn as Find;
