//! # FeatureCore::Registry::Feature::Table::Maintain::Reactor: one authored feature row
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
		"Reactor",

		"Maintain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::OptIn,

		"Maintain stateful sessions (Facts/Derivation/Validate/Build/Asset proactors)",
	)
	.Impl(
		"Legacy synchronous Maintain paths (unchanged default)",

		"Maintain reactor session proactors behind env gates",
	)
	.Hooks(&["feature-gate-honesty", "maintain-reactor-sessions"]),

use crate::Model::{FeatureRow, Policy, Strategy};
