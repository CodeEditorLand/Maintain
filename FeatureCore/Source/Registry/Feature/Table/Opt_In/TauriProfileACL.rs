//! # FeatureCore::Registry::Feature::Table::Opt_In::TauriProfileACL: one authored feature row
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
		"TauriProfileACL",

		"Mountain",

		"Host",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Profile-exact Tauri ACL/CSP projection",
	)
	.Impl(
		"Rust-native per-profile Tauri ACL gate on the host boundary",

		"Same ACL gate under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "tauri-surface-verify"]),

use crate::Model::{FeatureRow, Policy, Strategy};
