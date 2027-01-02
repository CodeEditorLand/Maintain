//! # FeatureCore::Registry::Feature::Table::Route_Gates::RouteServer: one authored feature row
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
		"RouteServer",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Server/RemoteWeb workbench host management branch",
	)
	.Impl(
		"Rust-native server management host branch (legacy non-reactor path)",

		"Same Rust-native server host branch under ReactorBackend",
	)
	.Workbenches(&["Server", "RemoteWeb"])
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

use crate::Model::{FeatureRow, Policy, Strategy};
