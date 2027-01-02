//! # FeatureCore::Registry::Feature::Table::Route_Gates::DevLog: one authored feature row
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
		"DevLog",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::DevLog,

		"Debug logging via the dev_log! host sink",
	)
	.Impl(
		"dev_log! stderr/session-file sink (non-reactor)",

		"Same dev_log! sink under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "dev-log-sink"]),

use crate::Model::{FeatureRow, Policy, Strategy};
