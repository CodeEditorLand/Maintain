//! # Scenario::Assertion::Evidence::Struct: one Evidence row
//!
//! ## Contract
//!
//! - `Struct`: the former `Assertion::Evidence` struct, derives, docs and pub fields verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `Evidence` router declares its siblings.

/// One assertion's evidence row.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Struct {
	/// Stable assertion identifier (`id` or `assertions[index]`).
	#[serde(rename = "id")]
	pub ID: String,

	/// Assertion kind.
	#[serde(rename = "kind")]
	pub Kind: String,

	/// Selected JSON path, omitted for root assertions.
	#[serde(rename = "path", default, skip_serializing_if = "Option::is_none")]
	pub Path: Option<String>,

	/// Canonical expected value.
	#[serde(rename = "expected")]
	pub Expected: Value,

	/// Canonical observed value.
	#[serde(rename = "actual")]
	pub Actual: Value,

	/// Whether the assertion passed.
	#[serde(rename = "pass")]
	pub Pass: bool,

	/// Human-readable comparison summary.
	#[serde(rename = "message")]
	pub Message: String,
}


use serde::{Deserialize, Serialize};

use serde_json::Value;
