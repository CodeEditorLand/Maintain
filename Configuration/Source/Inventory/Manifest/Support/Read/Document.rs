//! # Inventory::Manifest::Document: Read one TOML manifest as a document.
//!
//! ## Contract
//!
//! - `Fn`: Read one TOML manifest as a document.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// Read one TOML manifest as a document.
pub fn Fn(At:&Path) -> ErrorResultType<DocumentMut> {

	Hosted::Scan::File::Text(At)
		.map_err(|Cause| {
			RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause))
		})?
		.parse::<DocumentMut>()
		.map_err(|Cause| RuntimeErrorEnum::Manifest(format!("{}: {}", At.display(), Cause)))
}

use std::path::Path;

use toml_edit::{
	DocumentMut,
	TableLike,
	Value,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::Manifest::Kind;
