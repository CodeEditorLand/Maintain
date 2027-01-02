//! # FeatureCore::Registry::Feature::Table::Default_Members::Surface_Override: one authored feature row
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
		"Surface_Override",

		"Mountain",

		"Workbench",

		Strategy::UpstreamTypeScriptShim,

		Policy::Default,

		"Surface authored override tree (default member)",
	)
	.Requires(&["Surface_Generated"])
	.Hooks(&["feature-gate-honesty", "surface-tile-contract"]),

use crate::Model::{FeatureRow, Policy, Strategy};
