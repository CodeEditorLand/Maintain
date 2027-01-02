//! # FeatureCore::Registry::Feature::Table::Opt_In::MistWebSocket: one authored feature row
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
		"MistWebSocket",

		"Mountain",

		"Transport",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Mist WebSocket transport module (TierWebSocket=Mist)",
	)
	.Impl(
		"Rust-native Mist WebSocket transport at the host boundary",

		"Same transport under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "mist-websocket"]),

use crate::Model::{FeatureRow, Policy, Strategy};
