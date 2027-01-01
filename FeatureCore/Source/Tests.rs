//! # FeatureCore::Tests: canonical registry-row builder defaults
//!
//! ## Contract
//!
//! - Pure tests over `Model::FeatureRow::New` and `Model::CapabilityRow::New`:
//!   the constructors keep the documented defaults and the builder methods
//!   override only the named fields.
//! - Lives in the canonical registry crate, so every row-constructor call site
//!   stays inside `FeatureCore/Source` and the `fork-feature-registry`
//!   invariant sees no parallel registry declaration.
//!
//! ## Limits
//!
//! - `#[cfg(test)]` only: a normal build never compiles or runs these tests.

#[test]
fn Feature_Row_Builder_Keeps_Defaults_And_Overrides_Only_Named_Fields() {

	let Row = FeatureRow::New(
		"Example",

		"Mountain",

		"Feature",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"summary",
	)
	.Hosts(&["Tauri"])
	.Requires(&["FeatureCore"]);

	assert_eq!(Row.ID, "Example");

	assert_eq!(Row.Strategy, Strategy::UpstreamTypeScriptShim);

	assert_eq!(Row.Policy, Policy::OptIn);

	assert_eq!(Row.Hosts, &["Tauri"]);

	assert_eq!(Row.Requires, &["FeatureCore"]);

	assert_eq!(Row.TestHooks, &["feature-core-conformance"]);

	let Capability =
		CapabilityRow::New("Example", "Workbench", "A", &["A", "B"], "summary");

	assert_eq!(Capability.Strategy, Strategy::UpstreamTypeScriptShim);

	assert_eq!(Capability.Default, "A");
}

use crate::Model::{CapabilityRow, FeatureRow, Policy, Strategy};
