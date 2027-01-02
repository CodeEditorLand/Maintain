//! # Derivation::Catalog::Check_One: check one registered domain by id without writing
//!
//! ## Contract
//!
//! - `Fn(ID, Machine, Root) -> Option<Result<Vec<String>, Error>>`: `None` when the id is not registered, otherwise checks the row `Check` behavior under `Facts::Read_Only`.
//!
//! ## Limits
//!
//! - Read-only; see `Check_All`.

/// Check one registered domain by id; `None` when the id is not registered.
pub fn Fn(
	ID: &str,

	Machine: &Machine,

	Root: &Path,
) -> Option<Result<Vec<String>, Error>> {
	// A Check is read-only: see `Check_All`.
	let _Read_Only = ::Facts::Read_Only::Enter();

	Find(ID).map(|Entry| (Entry.Check)(Machine, Root))
}

use std::path::Path;

use Hosted::Derivation::{Error, Machine};

use super::Find::Fn as Find;
