//! # Inventory::Manifest::Found: One table of a document, when it is a table.
//!
//! ## Contract
//!
//! - `Fn`: One table of a document, when it is a table.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// One table of a document, when it is a table.
pub fn Fn<'A>(
	Document: &'A DocumentMut,

	Section: &str,
) -> Option<&'A dyn TableLike> {
	match Document.as_table().get(Section) {
		Some(Item::Table(Each)) => Some(Each),

		_ => None,
	}
}

use toml_edit::{DocumentMut, Item, TableLike, Value};
