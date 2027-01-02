//! # FeatureCore::Registry::Feature::Table::Rest::TestStage: one authored feature row
//!
//! ## Contract
//!
//! - `Const: FeatureRow`: the authored feature row (owner, domain, strategy,
//!   policy, description and requirements) verbatim.
//!
//! ## Limits
//!
//! - Data only; `Table::List::Const` concatenates every row in authored order.

pub const Const: FeatureRow = FeatureRow::New(
		"TestStage",

		"Rest",

		"Test",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Compile-time upstream test staging gate (Rest)",
	)
	.Hooks(&["upstream-tests", "test-build-contract"]),

use crate::Model::{FeatureRow, Policy, Strategy};
