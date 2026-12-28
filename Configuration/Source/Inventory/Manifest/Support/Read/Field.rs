//! # Inventory::Manifest::Field: One string field of a parsed JSON document.
//!
//! ## Contract
//!
//! - `Fn`: One string field of a parsed JSON document.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// One string field of a parsed JSON document.
pub fn Fn(Data:&serde_json::Value, Name:&str) -> Option<String> {

	match Data.get(Name) {
		Some(serde_json::Value::String(Each)) => Some(Each.clone()),

		_ => None,
	}
}

use toml_edit::{DocumentMut, Item, TableLike, Value};
