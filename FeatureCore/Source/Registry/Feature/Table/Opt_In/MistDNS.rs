//! # FeatureCore::Registry::Feature::Table::Opt_In::MistDNS: one authored feature row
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

		"Mountain",

		"Transport",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Mist Hickory-backed editor.land DNS server",
	)
	.Impl(
		"Rust-native DNS host service (Mist/DNS)",

		"Same DNS service under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty", "mist-dns"]),

use crate::Model::{FeatureRow, Policy, Strategy};
