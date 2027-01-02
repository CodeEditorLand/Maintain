//! # FeatureCore::Registry::Feature::Table::Air::MistDNS: one authored feature row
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
		"MistDNS",

		"Air",

		"Transport",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Air Mist DNS feature",
	)
	.Impl(
		"Rust-native DNS host service (Air)",

		"Same DNS service under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty"]),

use crate::Model::{FeatureRow, Policy, Strategy};
