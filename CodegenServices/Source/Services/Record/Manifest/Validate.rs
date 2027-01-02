//! # CodegenServices::Services::Record::Manifest::Validate: validate one authored Services manifest row
//!
//! ## Contract
//!
//! - `Fn(Body:&Struct) -> Result<(), String>`: rejects a manifest whose
//!   `Schema` is empty.
//!
//! ## Limits
//!
//! - Checks only the manifest header `Schema`; `Check::Validate::Fn` resolves
//!   the manifest rows' fact references against the Rest facts.

/// Validates one Services manifest row: Schema is required.
///
/// # Errors
///
/// Returns a message when `Schema` is empty.
pub fn Fn(Body: &Struct) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"CodegenServicesRecordManifest: Schema is required",
		));
	}

	Ok(())
}

use super::Model::Struct;
