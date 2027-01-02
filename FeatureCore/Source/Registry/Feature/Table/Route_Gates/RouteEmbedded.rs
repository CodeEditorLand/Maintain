//! # FeatureCore::Registry::Feature::Table::Route_Gates::RouteEmbedded: one authored feature row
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
		"RouteEmbedded",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Tauri asset-protocol embedded workbench branch",
	)
	.Impl(
		"Rust-native embedded asset-protocol host branch",

		"Same Rust-native embedded branch under ReactorBackend",
	)
	.Workbenches(&["Embedded"])
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

use crate::Model::{FeatureRow, Policy, Strategy};
