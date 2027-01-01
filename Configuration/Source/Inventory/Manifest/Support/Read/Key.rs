//! # Inventory::Manifest::Key: One string value under one table of a document.
//!
//! ## Contract
//!
//! - `Fn`: One string value under one table of a document.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// One string value under one table of a document.
pub fn Fn(Document: &DocumentMut, Section: &str, Name: &str) -> Option<String> {
	let Table = crate::Inventory::Manifest::Support::Read::Found::Fn(
		Document, Section,
	)?;

	match Table.get(Name) {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		},

		_ => None,
	}
}

use toml_edit::{DocumentMut, Item, TableLike, Value};
