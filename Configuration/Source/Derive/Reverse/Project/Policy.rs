//! # Derive::Reverse::Project::Policy: the committed policy and route facts
//!
//! ## Contract
//!
//! - `Struct`: the parsed `ReversePolicy.ts` table: `RouteFacts`, the flattened
//!   `LegacyAlias` keys, the `DynamicShape` / `DynamicProxy` target unions and
//!   the `DynamicSenders` file keys.
//! - `MUST` keep the policy sections that the generator validates or consumes;
//!   the audit-only sections stay in the same committed table and are read by
//!   `Test/Protocol/ReverseAudit.test.ts`.
//!
//! ## Limits
//!
//! - Does not validate the table; `Derive::Reverse::Extract::Fn` owns parsing
//!   and `Derive::Reverse::Fn` owns validation.
//! - Does not include the audit-only `WorkbenchOnly*` entries: the generator
//!   does not consume them.
//!
//! Because: one committed file is the shared source for the generator, the
//! audit and the temporary parity test.

use std::collections::BTreeMap;

use super::Route;

/// The generator-facing view of the committed policy table.
#[derive(Debug, Clone, Default)]
pub struct Struct {
	/// Every committed Phase 0 route fact.
	pub RouteFacts:Vec<Route::Fact>,

	/// Every legacy-alias key (flattened from `LegacyAliasGroups`).
	pub LegacyAlias:Vec<String>,

	/// Dynamic shape targets keyed by route key.
	pub DynamicShape:BTreeMap<String, Vec<String>>,

	/// Dynamic proxy targets keyed by route key.
	pub DynamicProxy:BTreeMap<String, Vec<String>>,

	/// Dynamic sender file keys from `DynamicSenderReasons`.
	pub DynamicSenders:Vec<String>,
}
