//! # FeatureCore::Registry::Feature::Table::Opt_In::Test: one authored feature row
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
		"Test",

		"Mountain",

		"Test",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Test-only tier gate (never selected by product profiles)",
	)
	.Hooks(&["upstream-tests"]),

use crate::Model::{FeatureRow, Policy, Strategy};
