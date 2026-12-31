//! # DecisionPolicy::Model: typed operation-class decision rows
//!
//! ## Contract
//!
//! - `Output` holds one `BBTreeMap<String, Decision>` keyed by `Kind/Key` plus
//!   `Summary`, `Findings` and the canonical `Digest`.
//! - Rows cover the non-inferable `OperationClass` timeout/retry policy (the
//!   23 authored rows shared with `Hosted::Backoff::Policy`) and the channel
//!   route policy families `ChannelRouteSwallow` / `ChannelRouteTier` /
//!   `ChannelRouteAlias` projected from the Common `IPC::Channel::Route`
//!   tables. Feature strategies, capability defaults and per-profile capability
//!   tiers are owned by the existing `Maintain.FeatureCore` projections, never
//!   re-emitted here.
//!   RPC method ownership is NOT modelled here:
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`
//!   (`MainThreadMethodRows`, generated from the typed policy owner
//!   `Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/Policy.rs`)
//!   is the single ownership artifact.
//! - No JSON artifact is emitted. Consumers read the generated typed TypeScript
//!   and Rust projections only; `Output` itself is the in-memory typed value
//!   carried by the derivation machine (and its cache codec).
//!
//! ## Limits
//!
//! - Data only: lookups over the generated tables live in the consuming
//!   Element, never here.

/// Schema tag of the in-memory decision-policy output.
pub const Schema:&str = "Land.DecisionPolicy/1";

/// Domain id registered with `Hosted::Derivation::Domain`.
pub const Domain:&str = "Maintain.DecisionPolicy";

/// Bump when a semantic change alters the emitted decisions or certificate.
pub const Version:&str = "decision-policy/4";

/// Generated TypeScript projection under Common's generated package tree,
/// consumed through
/// `@codeeditorland/common/Generated/DecisionPolicy/DecisionPolicy.js`.
pub const TypeScript_Artifact:&str =
	"Element/Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts";

/// Generated Rust projection consumed by Mountain.
pub const Rust_Artifact:&str =
	"Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs";

/// One typed decision with its provenance and reason.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Decision {
	/// Decision family: `OperationClass`.
	pub Kind:String,

	/// Stable lookup key within the family.
	pub Key:String,

	/// Decided value: `TimeoutMs=..;RetryMs=..`.
	pub Value:String,

	/// Human-readable reason the decision holds.
	pub Reason:String,

	/// Authored policy row the decision was derived from.
	pub Provenance:String,
}

/// Row counts of the typed decision map.
#[derive(
	Clone,
	Copy,
	Debug,
	Default,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
)]
pub struct Summary {
	pub OperationClasses:usize,

	pub ChannelRouteSwallows:usize,

	pub ChannelRouteTiers:usize,

	pub ChannelRouteAliases:usize,

	pub Total:usize,
}

/// One non-fatal derivation or validation finding.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Finding {
	/// `Error`, `Warning` or `Note`.
	pub Severity:String,

	/// Stable finding code, e.g. `decision-duplicate`.
	pub Code:String,

	pub Message:String,

	pub Subject:String,
}

/// Typed output of the decision-policy derivation.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Output {
	pub Schema:String,

	pub Domain:String,

	pub Version:String,

	/// Decisions keyed by `Kind/Key`; `BBTreeMap` gives deterministic order.
	pub Decisions:BBTreeMap<String, Decision>,

	pub Summary:Summary,

	pub Findings:Vec<Finding>,

	pub Digest:String,
}

use bbtree::unsync::BBTreeMap;
