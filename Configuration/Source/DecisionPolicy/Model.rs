//! # DecisionPolicy::Model: typed non-duplicated decision rows
//!
//! ## Contract
//!
//! - `Output` holds one `BTreeMap<String, Decision>` keyed by `Kind/Key` plus
//!   `Summary`, `Findings` and the canonical `Digest`.
//! - Rows cover only decisions with no other generated owner: `Feature`,
//!   `Capability` and `ProfileCapability` defaults derived from the existing
//!   `Maintain.FeatureCore` projection, and `OperationClass` timeout/retry
//!   policy authored in `Policy.rs`. RPC method ownership is NOT modelled here:
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`
//!   (`MainThreadMethodRows`, generated from `MainThreadProtocolPolicy.json`)
//!   is the single ownership artifact.
//! - No JSON artifact is emitted. Consumers read the generated typed TypeScript
//!   and Rust projections only; `Output` itself is the in-memory typed value
//!   carried by the derivation machine (and its cache codec).
//!
//! ## Limits
//!
//! - Data only: lookups over the generated tables live in the consuming
//!   Element, never here.

use std::collections::BTreeMap;

/// Schema tag of the in-memory decision-policy output.
pub const Schema:&str = "Land.DecisionPolicy/1";

/// Domain id registered with `Hosted::Derivation::Domain`.
pub const Domain:&str = "Maintain.DecisionPolicy";

/// Bump when a semantic change alters the emitted decisions or certificate.
pub const Version:&str = "decision-policy/2";

/// Generated TypeScript projection consumed by Sky/Wind.
pub const TypeScript_Artifact:&str =
	"Element/Sky/Source/Generated/DecisionPolicy/DecisionPolicy.ts";

/// Generated Rust projection consumed by Mountain.
pub const Rust_Artifact:&str =
	"Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs";

/// Existing FeatureCore projection (profiles, features, capabilities).
pub const FeatureCore_Fact:&str =
	".config/land/generated/feature-core/FeatureCore.json";

/// One typed decision with its provenance and reason.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Decision {
	/// Decision family: `OperationClass`, `Feature`, `Capability` or
	/// `ProfileCapability`.
	pub Kind:String,

	/// Stable lookup key within the family.
	pub Key:String,

	/// Decided value: `TimeoutMs=..;RetryMs=..`, a feature strategy, a
	/// capability default or a profile capability tier.
	pub Value:String,

	/// Human-readable reason the decision holds.
	pub Reason:String,

	/// Upstream fact or authored policy row the decision was derived from.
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

	pub Features:usize,

	pub Capabilities:usize,

	pub ProfileCapabilities:usize,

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

	/// Decisions keyed by `Kind/Key`; `BTreeMap` gives deterministic order.
	pub Decisions:BTreeMap<String, Decision>,

	pub Summary:Summary,

	pub Findings:Vec<Finding>,

	pub Digest:String,
}
