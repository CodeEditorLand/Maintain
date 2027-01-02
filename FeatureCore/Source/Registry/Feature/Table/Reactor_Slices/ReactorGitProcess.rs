//! # FeatureCore::Registry::Feature::Table::Reactor_Slices::ReactorGitProcess: one authored feature row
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
		"ReactorGitProcess",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Git subprocess lifecycle actor (ReactorBackend member)",
	)
	.Impl(
		"Legacy global git PID map (unchanged default)",

		"ReactorGitProcess single-owner git process actor",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
