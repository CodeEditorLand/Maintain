//! # FeatureCore::Registry::Feature::Table::Default_Members::ExtensionHostCocoon: one authored feature row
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
		"ExtensionHostCocoon",

		"Mountain",

		"ExtensionHost",

		Strategy::Cocoon,

		Policy::Default,

		"Cocoon extension-host runtime (default member)",
	)
	.Impl(
		"Cocoon extension-host runtime behind the upstream VS Code extension-host TypeScript shim",

		"Same Cocoon host; ReactorExtensionState/ReactorExtensionLock slices when enabled",
	)
	.Hooks(&["feature-gate-honesty", "extension-host-conformance"]),

use crate::Model::{FeatureRow, Policy, Strategy};
