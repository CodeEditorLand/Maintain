//! # FeatureCore::Registry::Feature::Table::Opt_In::Debug: one authored feature row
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
		"Debug",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Debug build diagnostics",
	)
	.Hooks(&["feature-gate-honesty"]),

use crate::Model::{FeatureRow, Policy, Strategy};
