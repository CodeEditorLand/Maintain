//! # FeatureCore::Registry::Feature::Table::Rest::RestReactorBuild: one authored feature row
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
		"RestReactorBuild",

		"Rest",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Rest single-parse reactor build gate (Browser/Node -reactor profiles)",
	)
	.Hosts(&["Browser", "Node"])
	.Impl(
		"Legacy multi-parse Rest compiler (unchanged default)",

		"Rest single-parse AST reactor build under RestReactorBuild",
	)
	.Hooks(&["feature-gate-honesty", "rest-reactor-build"]),

use crate::Model::{FeatureRow, Policy, Strategy};
