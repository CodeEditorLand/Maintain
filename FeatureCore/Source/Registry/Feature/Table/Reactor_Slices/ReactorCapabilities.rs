//! # FeatureCore::Registry::Feature::Table::Reactor_Slices::ReactorCapabilities: one authored feature row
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
		"ReactorCapabilities",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor capability routing slice",
	)
	.Impl(
		"Legacy non-reactor capability routing path (unchanged default)",

		"ReactorCapabilities slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
