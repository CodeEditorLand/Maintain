//! # FeatureCore::Registry::Feature::Table::Opt_In::Telemetry: one authored feature row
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
		"Telemetry",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Telemetry tier-gating feature",
	)
	.Hooks(&["feature-gate-honesty"]),

use crate::Model::{FeatureRow, Policy, Strategy};
