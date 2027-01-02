//! # FeatureCore::Registry::Feature::Table::Default_Members::terminals: one authored feature row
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
		"terminals",

		"Mountain",

		"Host",

		Strategy::UpstreamTypeScriptShim,

		Policy::Default,

		"Integrated terminal support (default member)",
	)
	.Impl(
		"Upstream VS Code terminal TypeScript over the Mountain PTY host boundary",

		"ReactorTerminal/ReactorTerminalState/ReactorTerminalFanout when enabled",
	)
	.Hooks(&["feature-gate-honesty", "terminal-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
