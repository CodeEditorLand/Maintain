//! # DeriveReverse::Reverse::Project::Policy::Struct: the generator-facing view of the authored policy table.
//!
//! ## Contract
//!
//! - `Struct`: the generator-facing view of the authored policy table.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Policy`; the parent module owns the
//!   shared contract.

/// The generator-facing view of the authored policy table.
#[derive(Debug, Clone, Default)]
pub struct Struct {
	/// Authored route keys with no Mountain/Vine sender witness, keyed by key
	/// and valued by reason.
	pub RouteKeys:BBTreeMap<String, String>,

	/// Authored `Shape`/`Proxy` targets for keys whose target is not derivable
	/// from the protocol method name.
	pub RouteBindings:BBTreeMap<String, Binding::Struct>,

	/// Authored route kind overrides for keys whose kind is not derivable from
	/// the signature or sender scan.
	pub RouteKinds:BBTreeMap<String, Kind::Struct>,

	/// Every legacy-alias key (flattened from `LegacyAliasGroups`).
	pub LegacyAlias:Vec<String>,

	/// Dynamic shape targets keyed by route key.
	pub DynamicShape:BBTreeMap<String, Vec<String>>,

	/// Dynamic proxy targets keyed by route key.
	pub DynamicProxy:BBTreeMap<String, Vec<String>>,

	/// Keys intentionally not mapped to a reverse route
	/// (`IntentionalUnmappedSenders`), keyed by key and valued by reason.
	pub IntentionalUnmapped:BBTreeMap<String, String>,

	/// Dynamic sender file keys from `DynamicSenderReasons`.
	pub DynamicSenders:Vec<String>,
}

use bbtree::unsync::BBTreeMap;

use crate::Reverse::Project::Policy::{Binding, Kind};
