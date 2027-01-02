//! # FeatureCore::Registry::Feature::Table::Opt_In::trace: one authored feature row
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
		"trace",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Opt-in trace measurement",
	)
	.Hooks(&["feature-gate-honesty"]),

use crate::Model::{FeatureRow, Policy, Strategy};
