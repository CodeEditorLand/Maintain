//! # FeatureCore::Registry::Feature::Table::Route_Gates::RouteIPC: one authored feature row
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
		"RouteIPC",

		"Mountain",

		"Route",

		Strategy::RustNativeHostBoundary,

		Policy::Route,

		"Vanilla IPC channel server over MountainChannelFrame",
	)
	.Impl(
		"Rust-native IPC channel server host branch",

		"Same Rust-native IPC server branch under ReactorBackend",
	)
	.Transports(&[Common::Domain::Route::Dimension::Transport::Enum::TauriChannel.As_Str(), Common::Domain::Route::Dimension::Transport::Enum::TauriIPC.As_Str()])
	.Hooks(&["feature-gate-honesty", "route-profile-parity"]),

use crate::Model::{FeatureRow, Policy, Strategy};
