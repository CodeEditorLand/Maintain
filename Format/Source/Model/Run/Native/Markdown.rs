//! # Format::Model::Run::Native::Markdown: the native rule of the `Markdown` pass
//!
//! ## Contract
//!
//! - `Fn`: run the Markdown table rule (`Rule::Markdown::Fn`) for one target and
//!   report its outcome.
//!
//! ## Limits
//!
//! - One leaf of `Format::Model::Run::Native`; the parent module owns the
//!   shared contract. The pass declaration (`Kind::Pass::Rows`) names this leaf
//!   as the `Markdown` native rule.

/// Run the Markdown table rule for one target.
///
/// # Errors
///
/// Returns `Err` when the rule fails on the file.
pub fn Fn(
	Target: &Target::Struct,
) -> ErrorResultType<Option<Outcome::FormatOutcomeRow>> {
	Ok(Some(crate::Rule::Markdown::Fn(Target)?))
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::{Outcome, Target};
