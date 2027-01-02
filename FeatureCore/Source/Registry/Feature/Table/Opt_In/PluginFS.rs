//! # FeatureCore::Registry::Feature::Table::Opt_In::PluginFS: one authored feature row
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
		"PluginFS",

		"Mountain",

		"Host",

		Strategy::TauriCommand,

		Policy::OptIn,

		"Opt-in tauri-plugin-fs command registration",
	)
	.Impl(
		"Tauri plugin filesystem commands behind the upstream VS Code file-service shim",

		"Same Tauri commands under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty"]),

use crate::Model::{FeatureRow, Policy, Strategy};
