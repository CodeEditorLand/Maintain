//! # FeatureCore::Registry::Feature::Table::Reactor_Slices::ReactorBackend: one authored feature row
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
		"ReactorBackend",

		"Mountain",

		"Reactor",

		Strategy::RustNativeHostBoundary,

		Policy::ReactorUmbrella,

		"ReactorBackend umbrella: every -reactor profile selects it",
	)
	.Requires(Reactor_Umbrella_Members)
	.Impl(
		"Legacy non-reactor implementations (unchanged default)",

		"ReactorBackend umbrella composing every Reactor* slice member",
	)
	.Hooks(&["feature-gate-honesty", "reactor-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
use crate::Registry::Reactor::Umbrella_Members::Const as Reactor_Umbrella_Members;
