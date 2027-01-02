//! # FeatureCore::Registry::Feature::Table::Opt_In::DebugREPL: one authored feature row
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
		"DebugREPL",

		"Mountain",

		"Diagnostics",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"DebugREPL control plane for live app testing",
	)
	.Requires(&["ResearchPreview"])
	.Impl(
		"Rust-native DebugREPL control plane on the host boundary",

		"Same control plane under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "repl-smoke"]),

use crate::Model::{FeatureRow, Policy, Strategy};
