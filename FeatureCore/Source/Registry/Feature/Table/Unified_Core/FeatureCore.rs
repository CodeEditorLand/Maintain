//! # FeatureCore::Registry::Feature::Table::Unified_Core::FeatureCore: one authored feature row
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
		"FeatureCore",

		"Mountain",

		"Route",

		Strategy::UpstreamTypeScriptShim,

		Policy::Default,

		"Unified feature-core umbrella: always selected by the composer and expanded into the five route gates",
	)
	.Requires(&[
		"RouteServer",

		"RouteWindow",

		"RouteEmbedded",

		"RouteIPC",

		"RouteCocoon",
	])
	.Hooks(&[
		"feature-gate-honesty",

		"feature-core-conformance",

		"route-profile-parity",
	]),

use crate::Model::{FeatureRow, Policy, Strategy};
