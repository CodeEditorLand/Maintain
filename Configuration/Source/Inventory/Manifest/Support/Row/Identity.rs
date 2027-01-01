//! # Inventory::Manifest::Identity: The row one manifest contributes to the inventory.
//!
//! ## Contract
//!
//! - `Fn`: The row one manifest contributes to the inventory.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// The row one manifest contributes to the inventory.
pub fn Fn(
	Target:&::Manifest::ManifestManifest,

	Inherited:Option<&str>,
) -> ErrorResultType<crate::Inventory::Row::InventoryRowRow> {

	let (Name, Version) = match Target.Kind {
		Kind::ManifestKindEnum::NPM => {
			crate::Inventory::Manifest::Support::Read::NPM::Fn(&Target.Path)?
		},

		Kind::ManifestKindEnum::Cargo => {
			let Document =
				crate::Inventory::Manifest::Support::Read::Document::Fn(
					&Target.Path,
				)?;

			(
				crate::Inventory::Manifest::Support::Read::Key::Fn(
					&Document, "package", "name",
				),

				crate::Inventory::Manifest::Support::Read::Carried::Fn(
					&Document, Inherited,
				),
			)
		},

		Kind::ManifestKindEnum::Python => {
			let Document =
				crate::Inventory::Manifest::Support::Read::Document::Fn(
					&Target.Path,
				)?;

			(
				crate::Inventory::Manifest::Support::Read::Key::Fn(
					&Document, "project", "name",
				),

				crate::Inventory::Manifest::Support::Read::Key::Fn(
					&Document, "project", "version",
				),
			)
		},
	};

	Ok(crate::Inventory::Row::InventoryRowRow {
		Kind:Target.Kind,
		Name,
		Path:Target.Path.clone(),
		Version,
	})
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::Manifest::Kind;
