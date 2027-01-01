//! # CodegenServices::Services::Facts: read the `services` and `schemas` fact rows
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<(Vec<Store::Contract::Service::Type>,
//!   Vec<Store::Contract::Schema::Type>)>`: read the `services` and `schemas`
//!   fact rows through `Build::Contract::Fact::Read::Fn` from the generated
//!   fact tree (or the legacy store when enabled).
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
) -> ErrorResultType<(
	Vec<Store::Contract::Service::Type>,

	Vec<Store::Contract::Schema::Type>,
)> {

	let StorePath =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	Ok((
		::Generator::Fact::Read::Fn(
			&StorePath,

			"services",

			Store::Contract::Service::Read,
		)
		.map_err(RuntimeErrorEnum::Manifest)?,

		::Generator::Fact::Read::Fn(
			&StorePath,

			"schemas",

			Store::Contract::Schema::Read,
		)
		.map_err(RuntimeErrorEnum::Manifest)?,
	))
}

use std::path::Path;

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};
