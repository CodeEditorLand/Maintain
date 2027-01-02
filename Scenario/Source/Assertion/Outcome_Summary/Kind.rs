//! # Scenario::Assertion::Outcome_Summary::Kind: canonical Container kind for one Outcome_Summary row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns.
//!
//! ## Limits
//!
//! - Macro output only.

// Canonical ScenarioOutcome_Summary Container kind (`Body = Outcome_Summary`).
Carrier::Define_Container_Kind!(
	Kind,
	"ScenarioOutcome_Summary",
	super::Struct::Struct,
	Columns = ["Total", "Passed", "Failed"]
);

