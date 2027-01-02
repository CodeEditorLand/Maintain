//! # Derivation::Catalog::Missing::Check: fallback for a registry row without Check behavior
//!
//! ## Contract
//!
//! - `Fn`: returns the historical `Derivation.Catalog` missing-Check error.
//!
//! ## Limits
//!
//! - Fallback only.

pub(crate) fn Fn(
	_Machine: &Machine,

	_Root: &Path,
) -> Result<Vec<String>, Error> {
	Err(Error::Fn(
		"Derivation.Catalog",
		String::from("no Check behavior registered for this derivation"),
	))
}

use std::path::Path;

use Hosted::Derivation::{Error, Machine};
