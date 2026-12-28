//! # DecisionPolicy::Model: typed decision rows with provenance and reason
//!
//! ## Contract
//!
//! - `Output` is the typed in-memory result of the derivation: one sorted
//!   `Decision` row per key, a `Summary` of counts, the non-fatal `Findings`
//!   and the canonical `Digest`.
//! - Every row carries `Kind`, `Key`, `Value`, `Reason`, `Provenance` and
//!   `Classified`. A row with an empty `Reason` or `Provenance`, a duplicate
//!   `(Kind, Key)` or `Classified = false` is rejected by the strict gate.
//! - `Schema` tags the generated artifact; `Domain` and `Version` match the
//!   `Hosted::Derivation::Domain` constants of `Derive::Domain`.
//!
//! ## Limits
//!
//! - Data only: lookups over the generated tables live in the consuming Element
//!   (Sky/Mountain), never here.

/// Schema tag of the generated decision-policy artifact.
pub const Schema:&str = "Land.DecisionPolicy/1";

/// Domain id registered with `Hosted::Derivation::Domain`.
pub const Domain:&str = "Maintain.DecisionPolicy";

/// Bump when a semantic change alters the emitted decisions or certificate.
pub const Version:&str = "decision-policy/1";

/// Generated JSON artifact, relative to the Land root.
pub const JSON_Artifact:&str =
	".config/land/generated/decision-policy/DecisionPolicy.json";

/// Generated TypeScript projection consumed by Sky/Wind.
pub const TS_Artifact:&str =
	"Element/Sky/Source/Generated/DecisionPolicy/DecisionPolicy.ts";

/// Generated Rust projection consumed by Mountain.
pub const Rust_Artifact:&str =
	"Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs";

/// Rest protocol fact table (89 MainThread channels, 565 methods).
pub const Protocol_Fact:&str =
	"Element/Rest/Generated/Fact/vscode-protocol.json";

/// Rest channel fact table (wire channel ids).
pub const Channel_Fact:&str = "Element/Rest/Generated/Fact/channels.json";

/// Generated FeatureCore projection (profiles, features, capabilities).
pub const FeatureCore_Fact:&str =
	".config/land/generated/feature-core/FeatureCore.json";

/// One typed decision with its provenance and reason.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Decision {
	/// Decision family: `RpcOwner`, `OperationClass`, `Feature`, `Capability`
	/// or `ProfileCapability`.
	pub Kind:String,

	/// Stable lookup key within the family.
	pub Key:String,

	/// Decided value (`StockRenderer|Mountain|Split|Unclassified`, a strategy
	/// or default, `TimeoutMs=..;RetryMs=..`, a profile capability tier).
	pub Value:String,

	/// Human-readable reason the decision holds.
	pub Reason:String,

	/// Upstream fact or authored policy row the decision was derived from.
	pub Provenance:String,

	/// False when the row is a transitional default awaiting an explicit rule;
	/// the strict gate rejects any unclassified row.
	pub Classified:bool,
}

/// Row counts of the typed decision table.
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
	pub RpcMethods:usize,

	pub RpcStockRenderer:usize,

	pub RpcMountain:usize,

	pub RpcSplit:usize,

	pub RpcUnclassified:usize,

	pub OperationClasses:usize,

	pub Features:usize,

	pub Capabilities:usize,

	pub ProfileCapabilities:usize,

	pub Total:usize,

	pub Unclassified:usize,
}

/// One non-fatal derivation or validation finding.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Finding {
	/// `Error`, `Warning` or `Note`.
	pub Severity:String,

	/// Stable finding code, e.g. `decision-unclassified`.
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

	pub Decisions:Vec<Decision>,

	pub Summary:Summary,

	pub Findings:Vec<Finding>,

	pub Digest:String,
}
