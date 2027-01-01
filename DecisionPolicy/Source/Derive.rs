//! # DecisionPolicy::Derive: derive the non-duplicated operation-class policy
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Output, String>` is pure: project the authored
//!   `Operation_Classes` rows shared with `Hosted::Backoff::Policy` into one
//!   `OperationClass/<Class>` `Decision` row each, keyed by `Kind/Key` in a
//!   `BBTreeMap`. Every row carries a reason and a provenance naming its
//!   authored policy row. No upstream fact file is read: `Maintain.FeatureCore`
//!   owns feature/capability/profile defaults and `MainThreadProtocol.ts` owns
//!   RPC ownership.
//! - `Validate_Fn(Output)` reports duplicate keys, empty provenance and summary
//!   drift as `Error` findings. It never rejects on ownership: there is no
//!   ownership backlog here.
//! - `Domain` implements `Hosted::Derivation::Domain`
//!   (`Maintain.DecisionPolicy`, `decision-policy/3`); `Artifacts` emits only
//!   the typed TypeScript and Rust projections (no JSON artifact); `Rows`
//!   projects the same decisions to typed `Derived::DecisionPolicy` rows
//!   published at the catalog emit boundary.
//!
//! ## Limits
//!
//! - No nested `Context::Derive`: the authored table is compiled into Hosted.
//! - `Derive` never writes; `Machine::Emit::<Domain>` is the only write path.

/// Input of the decision-policy domain: the Land root.
#[derive(Clone, Debug, Default)]
pub struct Input {

	pub Root: PathBuf,
}

impl Input {

	pub fn New(Root: impl Into<PathBuf>) -> Self { Input { Root: Root.into() } }
}

fn Push_Part(Buffer: &mut Vec<u8>, Text: &str) {

	Buffer.extend_from_slice(&(Text.len() as u64).to_le_bytes());

	Buffer.extend_from_slice(Text.as_bytes());
}

/// Length-prefixed SHA-256 of the canonical decision map.
pub fn Digest_Of(Output: &Output) -> String {

	let mut Buffer: Vec<u8> = Vec::new();

	Push_Part(&mut Buffer, Output.Schema.as_str());

	Push_Part(&mut Buffer, Output.Version.as_str());

	for (Map_Key, Row) in &Output.Decisions {
		Push_Part(
			&mut Buffer,

			&format!(
				"{}\t{}\t{}\t{}\t{}\t{}",

				Map_Key,

				Row.Kind,

				Row.Key,

				Row.Value,

				Row.Reason,

				Row.Provenance
			),
		);
	}

	Hosted::Digest::Bytes::Fn(&Buffer)
}

/// Derive the operation-class decision policy from `Root`.
///
/// # Errors
///
/// Never fails today; the `Result` keeps the derivation domain's fallible
/// contract for future authored sources.
pub fn Fn(_Root: &Path) -> Result<Output, String> {

	let mut Decisions: BBTreeMap<String, Decision> = BBTreeMap::new();

	let mut Operation_Classes: usize = 0;

	for Each in Policy::Operation_Class_Decisions() {
		Operation_Classes += 1;

		Decisions.insert(format!("{}/{}", Each.Kind, Each.Key), Each);
	}

	let mut ChannelRouteSwallows: usize = 0;

	let mut ChannelRouteTiers: usize = 0;

	let mut ChannelRouteAliases: usize = 0;

	for Each in Policy::Channel_Route_Decisions() {
		match Each.Kind.as_str() {
			"ChannelRouteSwallow" => ChannelRouteSwallows += 1,

			"ChannelRouteTier" => ChannelRouteTiers += 1,

			"ChannelRouteAlias" => ChannelRouteAliases += 1,

			_ => {},
		}

		Decisions.insert(format!("{}/{}", Each.Kind, Each.Key), Each);
	}

	let Summary = Summary {
		OperationClasses: Operation_Classes,

		ChannelRouteSwallows,

		ChannelRouteTiers,

		ChannelRouteAliases,

		Total: Decisions.len(),
	};

	let mut Output = Output {
		Schema: String::from(super::Model::Schema),

		Domain: String::from(super::Model::Domain),

		Version: String::from(super::Model::Version),

		Decisions,

		Summary,

		Findings: Vec::new(),

		Digest: String::new(),
	};

	Output.Findings = Validate_Fn(&Output);

	Output.Digest = Digest_Of(&Output);

	Ok(Output)
}

/// Validate one derived output: empty provenance, mismatched map keys and
/// summary drift are `Error` findings. There is no unclassified backlog here:
/// ownership lives in the generated `MainThreadProtocol.ts`.
pub fn Validate_Fn(Output: &Output) -> Vec<Finding> {

	let mut Findings: Vec<Finding> = Vec::new();

	for (Map_Key, Row) in &Output.Decisions {
		if Map_Key != &format!("{}/{}", Row.Kind, Row.Key) {
			Findings.push(Finding {
				Severity: String::from("Error"),

				Code: String::from("decision-key-drift"),

				Message: format!(
					"map key {Map_Key} does not match {} {}",

					Row.Kind, Row.Key
				),

				Subject: Row.Key.clone(),
			});
		}

		if Row.Reason.trim().is_empty() || Row.Provenance.trim().is_empty() {
			Findings.push(Finding {
				Severity: String::from("Error"),

				Code: String::from("decision-empty-provenance"),

				Message: format!(
					"decision {} {} has an empty reason or provenance",

					Row.Kind, Row.Key
				),

				Subject: Row.Key.clone(),
			});
		}
	}

	if Output.Summary.Total != Output.Decisions.len() {
		Findings.push(Finding {
			Severity: String::from("Error"),

			Code: String::from("decision-summary-drift"),

			Message: format!(
				"summary Total={} but rows={}",

				Output.Summary.Total,

				Output.Decisions.len()
			),

			Subject: String::from("Summary"),
		});
	}

	let Operation_Classes = Output
		.Decisions
		.values()
		.filter(|Each| Each.Kind == "OperationClass")
		.count();

	if Output.Summary.OperationClasses != Operation_Classes {
		Findings.push(Finding {
			Severity: String::from("Error"),

			Code: String::from("decision-summary-drift"),

			Message: format!(
				"summary OperationClasses={} but rows={Operation_Classes}",

				Output.Summary.OperationClasses
			),

			Subject: String::from("Summary"),
		});
	}

	for (Kind, Expected) in [
		("ChannelRouteSwallow", Output.Summary.ChannelRouteSwallows),

		("ChannelRouteTier", Output.Summary.ChannelRouteTiers),

		("ChannelRouteAlias", Output.Summary.ChannelRouteAliases),
	] {
		let Actual =
			Output.Decisions.values().filter(|Each| Each.Kind == Kind).count();

		if Expected != Actual {
			Findings.push(Finding {
				Severity: String::from("Error"),

				Code: String::from("decision-summary-drift"),

				Message: format!("summary {Kind}={Expected} but rows={Actual}"),

				Subject: String::from("Summary"),
			});
		}
	}

	Findings
}

/// The decision-policy derivation domain.
pub struct Domain;

impl DerivationDomain for Domain {

	type Input = Input;

	type Output = super::Model::Output;

	const ID: &'static str = super::Model::Domain;

	const VERSION: &'static str = super::Model::Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let Parts = [
			Part::Text(Self::ID),

			Part::Text(Self::VERSION),

			Part::Bare(Input.Root.join(
				"Element/Maintain/DecisionPolicy/Source/Policy.rs",
			)),

			Part::Bare(
				Input.Root.join("Substrate/Hosted/Source/Backoff/Policy.rs"),
			),

			Part::Bare(Input.Root.join(
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs",
			)),

			Part::Bare(Input.Root.join(
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Tier.rs",
			)),

			Part::Bare(Input.Root.join(
				"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Alias.rs",
			)),
		];

		Hosted::Derivation::Incremental::Fingerprint_Of(
			Self::ID,

			Self::VERSION,

			&Input.Root.to_string_lossy(),

			&Parts,
		)
	}

	fn Derive(
		Input: &Self::Input,

		Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Computed =
			Fn(&Input.Root).map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Each in &Computed.Findings {
			Context.Finding(
				match Each.Severity.as_str() {
					"Error" => Hosted::Derivation::Severity::Error,

					"Warning" => Hosted::Derivation::Severity::Warning,

					_ => Hosted::Derivation::Severity::Note,
				},

				Each.Code.as_str(),

				Each.Message.as_str(),

				Some(Each.Subject.as_str()),
			);
		}

		Ok(Computed)
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		Render::Artifacts(Input, Output)
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};

use super::{
	Model::{Decision, Finding, Output, Summary},
	Policy,
	Render,
};
