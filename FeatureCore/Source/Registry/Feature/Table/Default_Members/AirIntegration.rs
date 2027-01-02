//! # FeatureCore::Registry::Feature::Table::Default_Members::AirIntegration: one authored feature row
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
		"AirIntegration",

		"Mountain",

		"Host",

		Strategy::UpstreamTypeScriptShim,

		Policy::Default,

		"Air background indexing integration (default member)",
	)
	.Impl(
		"Upstream VS Code file-search shim backed by Air",

		"Same upstream shim; Air ReactorIndexer slice under ReactorIndexing for desktop -reactor profiles",
	)
	.Hooks(&["feature-gate-honesty", "air-indexing"]),

use crate::Model::{FeatureRow, Policy, Strategy};
