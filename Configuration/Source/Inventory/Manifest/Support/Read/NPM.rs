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
pub fn Fn(At:&Path) -> ErrorResultType<(Option<String>, Option<String>)> {

	let File = ::Manifest::NPM::Fn(At)?;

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

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Manifest::Kind;
