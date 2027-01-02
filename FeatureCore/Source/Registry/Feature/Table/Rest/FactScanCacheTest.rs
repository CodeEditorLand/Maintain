//! # FeatureCore::Registry::Feature::Table::Rest::FactScanCacheTest: one authored feature row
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
		"FactScanCacheTest",

		"Rest",

		"Test",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Fact-scan cache test gate",
	)
	.Hooks(&["fact-scan-cache"]),

use crate::Model::{FeatureRow, Policy, Strategy};
