//! # Registry::Drift::Push: append one registry finding row
//!
//! ## Contract
//!
//! - `Fn(Findings, Code, Message, Subject)`: appends one `Registry` owner
//!   finding at `Severity::Error`.
//!
//! ## Limits
//!
//! - Builds the finding only; callers own collection and ordering.

pub(crate) fn Fn(
	Findings: &mut Vec<Finding>,

	Code: &'static str,

	Message: String,

	Subject: Option<&'static str>,
) {
	Findings.push(Finding::New(
		"Registry",
		Severity::Error,
		Code,
		Message,
		Subject,
	));
}

use Hosted::Derivation::{Finding, Severity};
