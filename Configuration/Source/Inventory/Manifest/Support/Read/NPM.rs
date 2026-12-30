//! # Inventory::Manifest::NPM: The name and version one `package.json` declares.
//!
//! ## Contract
//!
//! - `Fn`: The name and version one `package.json` declares.
//!
//! ## Limits
//!
//! - One leaf of `Inventory::Manifest`; the parent module owns the shared
//!   contract.

/// The name and version one `package.json` declares.
pub fn Fn(At:&Path) -> Type<(Option<String>, Option<String>)> {
	let File = crate::Manifest::NPM::Fn(At)?;

	let File = M!(Take_Some_Or(File, Each, return Ok((None, None))));

	Ok((
		crate::Inventory::Manifest::Support::Read::Field::Fn(
			&File.Data, "name",
		),
		crate::Inventory::Manifest::Support::Read::Field::Fn(
			&File.Data, "version",
		),
	))
}

use std::{fs, path::Path};

use ::Generator::Runtime::Error::{Enum, Result::Type};

use crate::Manifest::Kind;
