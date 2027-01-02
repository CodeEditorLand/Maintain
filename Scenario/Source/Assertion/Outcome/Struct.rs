//! # Scenario::Assertion::Outcome::Struct: one Outcome row
//!
//! ## Contract
//!
//! - `Struct`: the former `Assertion::Outcome` struct, derives, docs and pub fields verbatim.
//!
//! ## Limits
//!
//! - Row data only; the `Outcome` router declares its siblings.

/// One `land.verification.outcome/1` document for a single step.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Struct {
	/// Outcome schema identifier.
	#[serde(rename = "schema")]
	pub Schema: String,

	/// Scenario identifier.
	#[serde(rename = "scenarioId")]
	pub Scenario_ID: String,

	/// Step identifier.
	#[serde(rename = "stepId")]
	pub Step_ID: String,

	/// Named observation the assertions read, when captured.
	#[serde(
		rename = "observation",
		default,
		skip_serializing_if = "Option::is_none"
	)]
	pub Observation: Option<String>,

	/// Outcome generation timestamp.
	#[serde(rename = "generatedAt")]
	pub Generated_At: String,

	/// Per-assertion evidence.
	#[serde(rename = "results")]
	pub Results: Vec<Evidence>,

	/// Assertion counts.
	#[serde(rename = "summary")]
	pub Summary: Outcome_Summary,

	/// `PASS` only when no assertion failed.
	#[serde(rename = "verdict")]
	pub Verdict: String,
}


use serde::{Deserialize, Serialize};

use super::super::Evidence::Struct as Evidence;
use super::super::Outcome_Summary::Struct as Outcome_Summary;
