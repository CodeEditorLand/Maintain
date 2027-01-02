//! # FeatureCore::Registry::Feature::Table::Reactor_Slices::ReactorNotificationProgress: one authored feature row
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
		"ReactorNotificationProgress",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::Reactor,

		"Notification progress coalescing actor (ReactorBackend member)",
	)
	.Impl(
		"Legacy inline notification progress emit (unchanged default)",

		"ReactorNotificationProgress coalescing actor",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
