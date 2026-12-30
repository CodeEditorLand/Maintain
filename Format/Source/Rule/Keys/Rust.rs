//! # Format::Rule::Keys::Rust: Sort the keys of `json!({ ... })` maps in one Rust file.
//!
//! ## Contract
//!
//! - `Fn`: Sort the keys of `json!({ ... })` maps in one Rust file.
//!
//! ## Limits
//!
//! - One leaf of `Format::Rule::Keys`; the parent module owns the shared
//!   contract.

/// Sort the keys of `json!({ ... })` maps in one Rust file.
///
/// # Errors
///
/// Returns `Err` when the file cannot be read or written.
pub fn Fn(Target:&Target::Struct) -> Type<Outcome::Struct> {
	crate::Rule::Keys::Apply::Fn(Target, crate::Rule::Keys::Transform::Fn)
}

use ::Generator::Runtime::Error::Result::Type;

use crate::{Outcome, Target};
