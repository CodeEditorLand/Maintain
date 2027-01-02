//! # FeatureCore::Registry::Feature::Table::Reactor_Slices::ReactorCommands: one authored feature row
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
		"ReactorCommands",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Reactor descriptor-backed command dispatch slice",
	)
	.Requires(&["ReactorCapabilities"])
	.Impl(
		"Legacy non-reactor command dispatch path (unchanged default)",

		"ReactorCommands descriptor-backed dispatch slice",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
