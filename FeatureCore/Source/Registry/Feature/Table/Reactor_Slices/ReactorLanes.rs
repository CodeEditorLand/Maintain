//! # FeatureCore::Registry::Feature::Table::Reactor_Slices::ReactorLanes: one authored feature row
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
		"ReactorLanes",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor bounded lanes slice",
	)
	.Impl(
		"Legacy non-reactor execution path (unchanged default)",

		"ReactorLanes bounded admission slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
