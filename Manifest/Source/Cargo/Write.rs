//! # Manifest::Cargo::Write: put the edited lines back on disk
//!
//! ## Contract
//!
//! - `Fn(File, Original) -> Type<bool>`: write `File` only when its current
//!   text differs from `Original`; returns whether it changed.
//! - `MUST` leave the file untouched when the text is identical.
//! - Refuses a write failure as `Enum::Manifest` carrying the path (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not preserve file permissions; parent creation and atomic replacement
//!   belong to `Hosted::File::Writes::WriteChanged`.
//!
//! Because: a version pass opens every manifest and changes very few, so an
//! unchanged file must not be rewritten.

/// Write the file back, and report whether the text changed.
///
/// # Errors
///
/// Returns `Enum::Manifest` carrying the path when writing the file fails.
pub fn Fn(File: &File::CargoFile, Original: &str) -> ErrorResultType<bool> {
	let Next = crate::Cargo::Text::Fn(File);

	if Next == Original {
		return Ok(false);
	}

	Hosted::File::Writes::WriteChanged::Fn(&File.Path, &Next).map_err(|Cause| {
		RuntimeErrorEnum::Manifest(format!(
			"{}: {}",
			File.Path.display(),
			Cause
		))
	})?;

	Ok(true)
}

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Cargo::File;
