//! # Code::Lookup::Rows: read the type schema rows from the store
//!
//! ## Contract
//!
//! - `Fn(Store:&Path) -> Result<Vec<Store::Contract::Schema::Type>, String>`:
//!   read the `schemas` fact table through `Build::Contract::Fact::Read::Fn`.
//!
//! ## Limits
//!
//! - One leaf of `Code::Lookup`; the parent module owns the shared contract.

/// Read the type schema rows from the store.
pub(crate) fn Fn(
	Store:&Path,
) -> Result<Vec<Store::Contract::Schema::Type>, String> {

	crate::Build::Contract::Fact::Read::Fn(
		Store,

		"schemas",

		Store::Contract::Schema::Read,
	)
}

use std::path::Path;
