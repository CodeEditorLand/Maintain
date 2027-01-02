//! # Format::Model::Run::Native::Rust: the native rules of the `Rust` pass
//!
//! ## Contract
//!
//! - `Fn`: run the key sort (`Rule::Keys::Rust::Fn`) and merge it with the
//!   blank-line rule (`Rule::Blank::Rust::Fn`) for one target, in that order.
//! - `MUST` keep the key-sort outcome first and the blank-line outcome second in
//!   `Run::Merge::Fn` (mechanism: the argument order).
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run::Native`; the parent module owns the
//!   shared contract. The pass declaration (`Kind::Pass::Rows`) names this leaf
//!   as the `Rust` native rule.

/// Run the Rust key sort and blank-line rule for one target.
///
/// # Errors
///
/// Returns `Err` when either rule fails on the file.
pub fn Fn(
	Target: &Target::Struct,
) -> ErrorResultType<Option<Outcome::FormatOutcomeRow>> {
	let Sorted = crate::Rule::Keys::Rust::Fn(Target)?;

	Ok(Some(crate::Model::Run::Merge::Fn(
		Sorted,
		crate::Rule::Blank::Rust::Fn(Target)?,
	)))
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
