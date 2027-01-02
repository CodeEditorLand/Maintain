//! # FeatureCore::Registry::Feature::Table::Route_Gates::RouteCocoon: one authored feature row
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
		"RouteCocoon",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Vine gRPC server for the Cocoon extension host",
	)
	.Impl(
		"Rust-native Vine gRPC server host branch",

		"Same Rust-native Vine gRPC server branch under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

use crate::Model::{FeatureRow, Policy, Strategy};
