//! # Derivation::Catalog::Missing::Run: fallback for a registry row without Run behavior
//!
//! ## Contract
//!
//! - `Fn`: returns the historical `Derivation.Catalog` missing-Run error.
//!
//! ## Limits
//!
//! - Fallback only.

/// Fallback used when a registry derivation has no behaviour adapter yet.
pub(crate) fn Fn(_Machine: &Machine, _Root: &Path) -> Result<Certificate, Error> {
	Err(Error::Fn(
		"Derivation.Catalog",
		String::from("no Run behavior registered for this derivation"),
	))
}

use std::path::Path;

use Hosted::Derivation::{Certificate, Error, Machine};
