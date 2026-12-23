//! # Derive::Reverse::Project::Policy: the authored reverse-route policy
//!
//! ## Contract
//!
//! - `Struct`: the parsed `ReversePolicy.ts` authored policy: the
//!   `RouteKeyGroups` allowlist keys, the `RouteBindings` shape/proxy targets,
//!   the `RouteKindOverrides` kinds, the flattened `LegacyAlias` keys, the
//!   `DynamicShape` / `DynamicProxy` target unions, the
//!   `IntentionalUnmappedSenders` keys and the `DynamicSenders` file keys.
//! - `Binding`: one authored `Shape`/`Proxy` target with its reason.
//! - `Kind`: one authored route kind list with its reason.
//! - `MUST` keep the policy sections that the generator validates or consumes;
//!   the generated `RouteFacts` export is an output and is not parsed here.
//!
//! ## Limits
//!
//! - Does not validate the table; `Derive::Reverse::Extract::Fn` owns parsing
//!   and `Derive::Reverse::Fn` owns validation.
//! - Does not include the audit-only `WorkbenchOnly*` entries: the generator
//!   does not consume them.
//!
//! Because: one authored file is the shared source for the generator and the
//! audit, while the derived facts are rendered back into its generated
//! `RouteFacts` section.

use std::collections::BTreeMap;

/// One authored `Shape`/`Proxy` target for a route key.
#[derive(Debug, Clone)]
pub struct Binding {
	/// The ext-host proxy shape (a `|` union for a dynamic selector).
	pub Shape:String,

	/// The ext-host proxy method (a `|` union for a dynamic selector).
	pub Proxy:String,

	/// Why the target is authored instead of derived.
	pub Reason:String,
}

/// One authored route kind override for a route key.
#[derive(Debug, Clone)]
pub struct Kind {
	/// The route kinds (`Notification`, `Request`, or both).
	pub Kinds:Vec<String>,

	/// Why the kind is authored instead of derived.
	pub Reason:String,
}

/// The generator-facing view of the authored policy table.
#[derive(Debug, Clone, Default)]
pub struct Struct {
	/// Authored route keys with no Mountain/Vine sender witness, keyed by key
	/// and valued by reason.
	pub RouteKeys:BTreeMap<String, String>,

	/// Authored `Shape`/`Proxy` targets for keys whose target is not derivable
	/// from the protocol method name.
	pub RouteBindings:BTreeMap<String, Binding>,

	/// Authored route kind overrides for keys whose kind is not derivable from
	/// the signature or sender scan.
	pub RouteKinds:BTreeMap<String, Kind>,

	/// Every legacy-alias key (flattened from `LegacyAliasGroups`).
	pub LegacyAlias:Vec<String>,

	/// Dynamic shape targets keyed by route key.
	pub DynamicShape:BTreeMap<String, Vec<String>>,

	/// Dynamic proxy targets keyed by route key.
	pub DynamicProxy:BTreeMap<String, Vec<String>>,

	/// Keys intentionally not mapped to a reverse route
	/// (`IntentionalUnmappedSenders`), keyed by key and valued by reason.
	pub IntentionalUnmapped:BTreeMap<String, String>,

	/// Dynamic sender file keys from `DynamicSenderReasons`.
	pub DynamicSenders:Vec<String>,
}
