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
pub fn Fn(At:&Path) -> Type<DocumentMut> {
	Hosted::Scan::File::Text(At)
		.map_err(|Cause| {
			Enum::Manifest(format!("{}: {}", At.display(), Cause))
		})?
		.parse::<DocumentMut>()
		.map_err(|Cause| Enum::Manifest(format!("{}: {}", At.display(), Cause)))
}

use std::{fs, path::Path};

use toml_edit::{DocumentMut, Item, TableLike, Value};
use ::Generator::Runtime::Error::{Enum, Result::Type};

use ::Manifest::Kind;
