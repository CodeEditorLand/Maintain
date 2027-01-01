//! # Code::Lookup::One: find one schema declaration by exact name
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Name:&str) ->
//!   Result<Option<Store::Contract::Schema::Type>, String>`: find one schema
//!   declaration by exact name.
//!
//! ## Limits
//!
//! - One leaf of `Code::Lookup`; the parent module owns the shared contract.

/// Find one schema declaration by exact name.
pub(crate) fn Fn(
	Store: &Path,

	Name: &str,
) -> Result<Option<Store::Contract::Schema::Type>, String> {
	let Rows = super::Rows::Fn(Store)?;

	let Exact = Rows.iter().find(|Each| Each.Name == Name).cloned();

	if Exact.is_some() {
		return Ok(Exact);
	}

	Ok(None)
}

use std::path::Path;
