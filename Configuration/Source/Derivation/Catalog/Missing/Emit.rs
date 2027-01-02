//! # Derivation::Catalog::Missing::Emit: fallback for a registry row without Emit behavior
//!
//! ## Contract
//!
//! - `Fn`: returns the historical `Derivation.Catalog` missing-Emit error.
//!
//! ## Limits
//!
//! - Fallback only.

pub(crate) fn Fn(
	_Machine: &Machine,

	_Root: &Path,
) -> Result<Vec<Emitted>, Error> {
	Err(Error::Fn(
		"Derivation.Catalog",
		String::from("no Emit behavior registered for this derivation"),
	))
}

use std::path::Path;

use Hosted::Derivation::{Emitted, Error, Machine};
