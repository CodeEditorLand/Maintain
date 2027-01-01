//! # Inventory::Manifest::Carried: The version a Cargo package declares, resolving the workspace form.
//!
//! ## Contract
//!
//! - `Fn`: The version a Cargo package declares, resolving the workspace form.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// The version a Cargo package declares, resolving the workspace form.
pub fn Fn(Document: &DocumentMut, Inherited: Option<&str>) -> Option<String> {
	let Package = crate::Inventory::Manifest::Support::Read::Found::Fn(
		Document, "package",
	)?;

	match Package.get("version") {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		},

		Some(Item::Value(Value::InlineTable(Each))) => {
			match Each.get("workspace") {
				Some(Value::Boolean(Flag)) => {
					match *Flag.value() {
						true => Inherited.map(str::to_string),

						false => None,
					}
				},

				_ => None,
			}
		},

		_ => None,
	}
}

use toml_edit::{DocumentMut, Item, TableLike, Value};
