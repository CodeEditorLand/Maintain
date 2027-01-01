//! # DecisionPolicy::Model: typed operation-class decision rows
//!
//! ## Contract
//!
//! - `Output` holds one `BBTreeMap<String, Decision>` keyed by `Kind/Key` plus
//!   `Summary`, `Findings` and the canonical `Digest`.
//! - Rows cover the non-inferable `OperationClass` timeout/retry policy (the 23
//!   authored rows shared with `Hosted::Backoff::Policy`) and the channel route
//!   policy families `ChannelRouteSwallow` / `ChannelRouteTier` /
//!   `ChannelRouteAlias` projected from the Common `IPC::Channel::Route`
//!   tables. Feature strategies, capability defaults and per-profile capability
//!   tiers are owned by the existing `Maintain.FeatureCore` projections, never
//!   re-emitted here. RPC method ownership is NOT modelled here:
//!   `Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts`
//!   (`MainThreadMethodRows`, generated from the typed policy owner
//!   `Element/Maintain/CodegenMainThreadProtocol/Source/MainThreadProtocol/
//!   Policy.rs`) is the single ownership artifact.
//! - No JSON artifact is emitted. Consumers read the generated typed TypeScript
//!   and Rust projections only; `Output` itself is the in-memory typed value
//!   carried by the derivation machine (and its cache codec).
//!
//! ## Limits
//!
//! - Data only: lookups over the generated tables live in the consuming
//!   Element, never here.

/// Schema tag of the in-memory decision-policy output.
pub const Schema: &str = "Land.DecisionPolicy/1";

/// Domain id registered with `Hosted::Derivation::Domain`.
pub const Domain: &str = "Maintain.DecisionPolicy";

/// Bump when a semantic change alters the emitted decisions or certificate.
pub const Version: &str = "decision-policy/4";

/// Generated TypeScript projection under Common's generated package tree,
/// consumed through
/// `@codeeditorland/common/Generated/DecisionPolicy/DecisionPolicy.js`.
pub const TypeScript_Artifact: &str =
	"Element/Common/TypeScript/Generated/DecisionPolicy/DecisionPolicy.ts";

/// Generated Rust projection consumed by Mountain.
pub const Rust_Artifact: &str =
	"Element/Mountain/Configuration/Generated/DecisionPolicy/DecisionPolicy.rs";

/// One typed decision with its provenance and reason.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Decision {
	/// Decision family: `OperationClass`.
	pub Kind: String,

	/// Stable lookup key within the family.
	pub Key: String,

	/// Decided value: `TimeoutMs=..;RetryMs=..`.
	pub Value: String,

	/// Human-readable reason the decision holds.
	pub Reason: String,

	/// Authored policy row the decision was derived from.
	pub Provenance: String,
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
	pub OperationClasses: usize,

	pub ChannelRouteSwallows: usize,

	pub ChannelRouteTiers: usize,

	pub ChannelRouteAliases: usize,

	pub Total: usize,
}

/// One non-fatal derivation or validation finding.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Finding {
	/// `Error`, `Warning` or `Note`.
	pub Severity: String,

	/// Stable finding code, e.g. `decision-duplicate`.
	pub Code: String,

	pub Message: String,

	pub Subject: String,
}

/// Typed output of the decision-policy derivation.
#[derive(
	Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub struct Output {
	pub Schema: String,

	pub Domain: String,

	pub Version: String,

	/// Decisions keyed by `Kind/Key`; `BBTreeMap` gives deterministic order.
	pub Decisions: BBTreeMap<String, Decision>,

	pub Summary: Summary,

	pub Findings: Vec<Finding>,

	pub Digest: String,
}

/// Validates one decision row: Kind, Key and Value are required.
pub fn Validate_Decision(Body: &Decision) -> Result<(), String> {
	if Body.Kind.trim().is_empty()
		|| Body.Key.trim().is_empty()
		|| Body.Value.trim().is_empty()
	{
		return Err(format!(
			"decision-policy row `{}/{}`: Kind, Key and Value are required",
			Body.Kind, Body.Key
		));
	}

	Ok(())
}

/// Validates the row counts: Total equals the sum of the four decision
/// families.
pub fn Validate_Summary(Body: &Summary) -> Result<(), String> {
	if Body.OperationClasses
		+ Body.ChannelRouteSwallows
		+ Body.ChannelRouteTiers
		+ Body.ChannelRouteAliases
		!= Body.Total
	{
		return Err(format!(
			"decision-policy summary: {} + {} + {} + {} != {}",
			Body.OperationClasses,
			Body.ChannelRouteSwallows,
			Body.ChannelRouteTiers,
			Body.ChannelRouteAliases,
			Body.Total
		));
	}

	Ok(())
}

/// Validates one finding: Severity, Code and Message are required.
pub fn Validate_Finding(Body: &Finding) -> Result<(), String> {
	if Body.Severity.trim().is_empty()
		|| Body.Code.trim().is_empty()
		|| Body.Message.trim().is_empty()
	{
		return Err(format!(
			"decision-policy finding `{}`: Severity, Code and Message are required",
			Body.Code
		));
	}

	Ok(())
}

/// Validates the derivation output: schema/domain/version tags, summary total
/// and decision keys.
pub fn Validate_Output(Body: &Output) -> Result<(), String> {
	if Body.Schema != Schema {
		return Err(format!(
			"decision-policy schema `{}`, expected `{Schema}`",
			Body.Schema
		));
	}

	if Body.Domain != Domain {
		return Err(format!(
			"decision-policy domain `{}`, expected `{Domain}`",
			Body.Domain
		));
	}

	if Body.Version != Version {
		return Err(format!(
			"decision-policy version `{}`, expected `{Version}`",
			Body.Version
		));
	}

	Validate_Summary(&Body.Summary)?;

	if Body.Summary.Total != Body.Decisions.len() {
		return Err(format!(
			"decision-policy summary total {} != decisions {}",
			Body.Summary.Total,
			Body.Decisions.len()
		));
	}

	for (Key, Value) in &Body.Decisions {
		Validate_Decision(Value)?;

		if Key != &format!("{}/{}", Value.Kind, Value.Key) {
			return Err(format!(
				"decision-policy map key `{Key}` must equal `Kind/Key` of `{}/{}`",
				Value.Kind, Value.Key
			));
		}
	}

	Ok(())
}

// Canonical Container kind for one decision row (`Body = Decision`).
Common::Define_Notice_Kind!(
	DecisionKind,
	"DecisionPolicyDecision",
	Decision,
	Columns = ["Kind", "Key", "Value", "Reason", "Provenance"],
	Validate = Validate_Decision
);
/// Canonical Container row for one decision.
pub type DecisionContainer = Common::Notice::Row<DecisionKind>;

// Canonical Container kind for the row counts (`Body = Summary`).
Common::Define_Notice_Kind!(
	SummaryKind,
	"DecisionPolicySummary",
	Summary,
	Columns = [
		"OperationClasses",
		"ChannelRouteSwallows",
		"ChannelRouteTiers",
		"ChannelRouteAliases",
		"Total"
	],

	Validate = Validate_Summary
);

/// Canonical Container row for the row counts.
pub type SummaryContainer = Common::Notice::Row<SummaryKind>;

// Canonical Container kind for one finding (`Body = Finding`).
Common::Define_Notice_Kind!(
	FindingKind,

	"DecisionPolicyFinding",

	Finding,

	Columns = ["Severity", "Code", "Message", "Subject"],

	Validate = Validate_Finding
);

/// Canonical Container row for one finding.
pub type FindingContainer = Common::Notice::Row<FindingKind>;

// Canonical Container kind for the derivation output (`Body = Output`).
Common::Define_Notice_Kind!(
	OutputKind,

	"DecisionPolicyOutput",

	Output,

	Columns = [
		"Schema",

		"Domain",

		"Version",

		"Decisions",

		"Summary",

		"Findings",

		"Digest"
	],

	Validate = Validate_Output
);

/// Canonical Container row for the derivation output.
pub type OutputContainer = Common::Notice::Row<OutputKind>;

impl Summary {

	/// Total decisions measured in Containers (1 decision = 1 C).
	pub fn Measure(&self) -> Common::Notice::ContainerCount {
		Common::Notice::ContainerCount::New(self.Total as u64)
	}

	/// Wraps these counts as one canonical Container row.
	pub fn As_Container(&self) -> SummaryContainer {
		SummaryContainer::From_Body(
			String::from("DecisionPolicy:Summary"),

			*self,
		)
	}
}

impl Decision {

	/// Wraps this decision as one canonical Container row.
	pub fn As_Container(&self) -> DecisionContainer {
		DecisionContainer::From_Body(
			format!("Decision:{}/{}", self.Kind, self.Key),

			self.clone(),
		)
	}
}

impl Finding {

	/// Wraps this finding as one canonical Container row.
	pub fn As_Container(&self) -> FindingContainer {
		FindingContainer::From_Body(
			format!("Finding:{}:{}", self.Code, self.Subject),

			self.clone(),
		)
	}
}

impl Output {

	/// Wraps this derivation output as one canonical Container row.
	pub fn As_Container(&self) -> OutputContainer {
		OutputContainer::From_Body(
			String::from("DecisionPolicy:Output"),

			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
