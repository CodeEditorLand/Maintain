//! # FeatureCore::Registry::Feature::Table::Air::ReactorIndexing: one authored feature row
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
		"ReactorIndexing",

		"Air",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Air background indexing ReactorIndexer slice (desktop -reactor profiles select ReactorIndexing)",
	)
	.Impl(
		"Legacy inline Air indexing (unchanged when ReactorIndexing is off)",

		"Air ReactorIndexer single-owner indexing reactor under ReactorIndexing",
	)
	.Hooks(&["feature-gate-honesty", "air-indexing-reactor"]),

use crate::Model::{FeatureRow, Policy, Strategy};
