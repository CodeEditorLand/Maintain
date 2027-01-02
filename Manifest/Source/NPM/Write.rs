//! # Manifest::NPM::Write: serialise the document back to disk
//!
//! ## Contract
//!
//! - `Fn(File) -> Type<bool>`: serialise `File.Data` with tab indentation and
//!   one trailing newline; write only when it differs from `File.Text`,
//!   returning whether it changed.
//! - `MUST` render with tab indentation and a trailing newline.
//! - Refuses a serialisation, UTF-8 or write failure as `Enum::Manifest`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not preserve original key order beyond what serde emits; parent
//!   creation and atomic replacement belong to `Hosted::File::Writes::WriteChanged`.
//!
//! Because: a JSON rewrite is a whole-file rewrite, so the comparison against
//! `File.Text` is the only guard against churn.
//!
//! Implementation detail: `Render::Fn` is used by `Fn` alone.

mod Render;

/// Write the file back, and report whether the text changed.
///
/// # Errors
///
/// Returns `Enum::Manifest` when serialisation, UTF-8 conversion or writing
/// the file fails.
pub fn Fn(File: &File::NPMFileRow) -> ErrorResultType<bool> {
	let Next = crate::NPM::Write::Render::Fn(&File.Data)?;

	if Next == File.Text {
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

use crate::NPM::File;
