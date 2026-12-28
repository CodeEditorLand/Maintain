//! # Inventory::Manifest::Workspace: The version the workspace root declares for its members.
//!
//! ## Contract
//!
//! - `Fn`: The version the workspace root declares for its members.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// The version the workspace root declares for its members.
pub fn Fn(LandRoot:&Path) -> Option<String> {

	let Document = crate::Inventory::Manifest::Support::Read::Document::Fn(
		&LandRoot.join("Cargo.toml"),
	)
	.ok()?;

	let Workspace = crate::Inventory::Manifest::Support::Read::Found::Fn(
		&Document,

		"workspace",
	)?;

	let Package = match Workspace.get("package") {
		Some(Item::Table(Each)) => Each,

		_ => return None,
	};

	match Package.get("version") {
		Some(Item::Value(Value::String(Each))) => {
			Some(Each.value().to_string())
		},

		_ => None,
	}
}

use std::{fs, path::Path};

use toml_edit::{DocumentMut, Item, TableLike, Value};
