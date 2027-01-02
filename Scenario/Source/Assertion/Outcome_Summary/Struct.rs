//! # Scenario::Assertion::Outcome_Summary::Struct: one Outcome_Summary row
//!
//! ## Contract
//!
//! - `Struct`: the former `Assertion::Outcome_Summary` struct, derives, docs and pub fields verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `Outcome_Summary` router declares its siblings.

/// Counts for one outcome document.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {
	/// Total assertions evaluated.
	#[serde(rename = "total")]
	pub Total: usize,

	/// Assertions that passed.
	#[serde(rename = "passed")]
	pub Passed: usize,

	/// Assertions that failed.
	#[serde(rename = "failed")]
	pub Failed: usize,
}


use serde::{Deserialize, Serialize};
