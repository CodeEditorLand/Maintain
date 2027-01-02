//! # FeatureCore::Registry::Feature::Table::Maintain::TestStage: one authored feature row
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

		"Maintain",

		"Test",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Compile-time upstream test publishing gate (Maintain)",
	)
	.Hooks(&["upstream-tests", "test-build-contract"]),

use crate::Model::{FeatureRow, Policy, Strategy};
