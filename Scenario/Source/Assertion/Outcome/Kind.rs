//! # Scenario::Assertion::Outcome::Kind: canonical Container kind for one Outcome row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only.

// Canonical ScenarioOutcome Container kind (`Body = Outcome`).
Carrier::Define_Container_Kind!(
	Kind,
	"ScenarioOutcome",
	super::Struct::Struct,
	Columns = [
		"Schema",
		"Scenario_ID",
		"Step_ID",
		"Observation",
		"Generated_At",
		"Results",
		"Summary",
		"Verdict"
	],
	Validate = super::Validate::Fn
);

