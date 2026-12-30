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
pub fn Fn(Target:&Target::Struct) -> Type<Outcome::Struct> {
	crate::Format::Rule::Keys::Apply::Fn(
		Target,
		Style::Keys::Collect::Transform_TypeScript::Fn,
	)
}

use ::Generator::Runtime::Error::Result::Type;

use crate::Format::{Outcome, Target};
