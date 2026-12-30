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
	Target:&crate::Manifest::Struct,

	Inherited:Option<&str>,
) -> Type<crate::Inventory::Row::Struct> {
	let (Name, Version) = match Target.Kind {
		Kind::Enum::NPM => {
			crate::Inventory::Manifest::Support::Read::NPM::Fn(&Target.Path)?
		},

		Kind::Enum::Cargo => {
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

		Kind::Enum::Python => {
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

	Ok(crate::Inventory::Row::Struct {
		Kind:Target.Kind,
		Name,
		Path:Target.Path.clone(),
		Version,
	})
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Enum, Result::Type};

use crate::Manifest::Kind;
