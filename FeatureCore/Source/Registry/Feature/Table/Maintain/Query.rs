//! # FeatureCore::Registry::Feature::Table::Maintain::Query: one authored feature row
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
		"Query",

		"Maintain",

		"Query",

		Strategy::UpstreamTypeScriptShim,

		Policy::OptIn,

		"Maintain Query capability",
	)
	.Hooks(&["feature-gate-honesty"]),

use crate::Model::{FeatureRow, Policy, Strategy};
