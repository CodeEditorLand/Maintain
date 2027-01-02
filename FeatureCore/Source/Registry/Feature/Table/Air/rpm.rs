//! # FeatureCore::Registry::Feature::Table::Air::rpm: one authored feature row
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
		"rpm",

		"Air",

		"Packaging",

		Strategy::OS,

		Policy::OptIn,

		"Linux rpm packaging feature",
	)
	.Impl(
		"OS packaging integration",

		"Same OS packaging integration under ReactorBackend",
	)
	.Hooks(&["feature-gate-honesty"]),

use crate::Model::{FeatureRow, Policy, Strategy};
