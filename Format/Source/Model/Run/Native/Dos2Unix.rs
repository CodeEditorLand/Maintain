//! # Format::Model::Run::Native::Dos2Unix: the native rule of the `Dos2Unix` pass
//!
//! ## Contract
//!
//! - `Fn`: run the line-ending rule (`Rule::LineEnding::Fn`) for one target and
//!   report its outcome.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run::Native`; the parent module owns the
//!   shared contract. The pass declaration (`Kind::Pass::Rows`) names this leaf
//!   as the `Dos2Unix` native rule.

/// Run the line-ending rule for one target.
///
/// # Errors
///
/// Returns `Err` when the rule fails on the file.
pub fn Fn(
	Target: &Target::Struct,
) -> ErrorResultType<Option<Outcome::FormatOutcomeRow>> {
	Ok(Some(crate::Rule::LineEnding::Fn(Target)?))
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
