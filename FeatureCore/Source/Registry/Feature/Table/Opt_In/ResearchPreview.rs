//! # FeatureCore::Registry::Feature::Table::Opt_In::ResearchPreview: one authored feature row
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
		"ResearchPreview",

		"Mountain",

		"Diagnostics",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Research-preview instrumentation gate",
	)
	.Hooks(&["feature-gate-honesty"]),

use crate::Model::{FeatureRow, Policy, Strategy};
