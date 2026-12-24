//! # Codegen::Generator::Services::Facts: read the `services` and `schemas` fact rows
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<(Vec<Store::Contract::Service::Type>,
//!   Vec<Store::Contract::Schema::Type>)>`: read the `services` and `schemas` fact rows
//!   through `Build::Contract::Fact::Read::Fn` from the generated fact tree (or the legacy
//!   store when enabled).
//!
//! ## Limits
//!
//! - Does not validate the rows; `Check::Validate::Fn` owns validation.

/// Read the `services` and `schemas` fact rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a fact tree cannot be parsed.
pub fn Fn(
	LandRoot:&Path,
) -> Type<(Vec<Store::Contract::Service::Type>, Vec<Store::Contract::Schema::Type>)> {
	let StorePath = LandRoot.join("Target").join("Knowledge.redb");

	let Services =
		crate::Build::Contract::Fact::Read::Fn(
			&StorePath,
			"services",
			Store::Contract::Service::Read,
		)
			.map_err(Enum::Manifest)?;

	let Schemas =
		crate::Build::Contract::Fact::Read::Fn(
			&StorePath,
			"schemas",
			Store::Contract::Schema::Read,
		)
			.map_err(Enum::Manifest)?;

	Ok((Services, Schemas))
}

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};
