//! # FeatureCore::Registry::Feature::Table::Route_Gates::RouteWindow: one authored feature row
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
		"RouteWindow",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Tauri window builder branch",
	)
	.Impl(
		"Rust-native Tauri window builder host branch",

		"Same Rust-native window builder branch under ReactorBackend",
	)
	.Hosts(&["Tauri"])
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

use crate::Model::{FeatureRow, Policy, Strategy};
