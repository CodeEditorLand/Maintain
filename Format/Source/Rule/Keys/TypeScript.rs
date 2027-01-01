//! # Format::Rule::Keys::TypeScript: Sort the keys of object literals in one script file.
//!
//! ## Contract
//!
//! - `Fn`: Sort the keys of object literals in one script file.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys`; the parent module owns the shared
//!   contract.

/// Sort the keys of object literals in one script file.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(
	Target: &Target::Struct,
) -> ErrorResultType<Outcome::FormatOutcomeRow> {
	crate::Rule::Keys::Apply::Fn(
		Target,
		Style::Keys::Collect::Transform_TypeScript::Fn,
	)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
