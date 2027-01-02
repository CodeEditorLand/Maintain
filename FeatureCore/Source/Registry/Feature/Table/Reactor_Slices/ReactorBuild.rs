//! # FeatureCore::Registry::Feature::Table::Reactor_Slices::ReactorBuild: one authored feature row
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
		"ReactorBuild",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::BuildOnly,

		"Build-script-only reactor gate (no runtime dependency)",
	)
	.Impl(
		"Legacy synchronous build pipeline (unchanged default)",

		"Typed incremental build reactor/caches behind ReactorBuild",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
