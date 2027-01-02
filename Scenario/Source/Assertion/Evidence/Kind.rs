//! # Scenario::Assertion::Evidence::Kind: canonical Container kind for one Evidence row
//!
//! ## Contract
//!
//! - `Kind`: macro-generated Container kind with the former columns and `super::Validate::Fn` hook.
//!
//! ## Limits
//!
//! - Macro output only.

// Canonical ScenarioEvidence Container kind (`Body = Evidence`).
Carrier::Define_Container_Kind!(
	Kind,
	"ScenarioEvidence",
	super::Struct::Struct,
	Columns = ["ID", "Kind", "Path", "Expected", "Actual", "Pass", "Message"],
	Validate = super::Validate::Fn
);

