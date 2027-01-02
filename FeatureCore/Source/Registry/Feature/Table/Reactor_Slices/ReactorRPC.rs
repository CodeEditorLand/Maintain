//! # FeatureCore::Registry::Feature::Table::Reactor_Slices::ReactorRPC: one authored feature row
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
		"ReactorRPC",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor RPC slice",
	)
	.Impl(
		"Legacy non-reactor RPC path (unchanged default)",

		"ReactorRPC slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
