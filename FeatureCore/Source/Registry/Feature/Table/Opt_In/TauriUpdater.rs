//! # FeatureCore::Registry::Feature::Table::Opt_In::TauriUpdater: one authored feature row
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
		"TauriUpdater",

		"Mountain",

		"Host",

		Strategy::TauriCommand,

		Policy::OptIn,

		"Opt-in tauri-plugin-updater runtime plugin registration",
	)
	.Impl(
		"Tauri updater plugin consuming plugins.updater from the binary.updater owner",

		"Same updater plugin under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "tauri-surface-verify"]),

use crate::Model::{FeatureRow, Policy, Strategy};
