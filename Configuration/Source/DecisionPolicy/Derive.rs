//! # DecisionPolicy::Derive: derive the one decision policy from facts
//!
//! ## Contract
//!
//! - `Fn(Root) -> Result<Output, String>` is pure: read the Rest protocol fact
//!   (`vscode-protocol.json`), the channel fact (`channels.json`), the
//!   generated FeatureCore projection and the authored `Policy` overlay, then
//!   emit one sorted `Decision` row per RPC method, operation class, feature,
//!   capability and profile capability. Every row carries a reason and a
//!   provenance naming its upstream fact or policy row.
//! - `Validate_Fn(Output, Strict)` reports duplicate keys, empty provenance,
//!   summary drift and unclassified rows. `Strict = true` rejects any
//!   unclassified row (the gate); `Strict = false` records the backlog as a
//!   `Note` so derivation stays honest while methods await audit.
//! - `Domain` implements `Hosted::Derivation::Domain`
//!   (`Maintain.DecisionPolicy`, `decision-policy/1`); `Artifacts` emits the
//!   JSON table plus the generated TypeScript and Rust projections.
//!
//! ## Limits
//!
//! - No nested `Context::Derive`: Rest facts and FeatureCore are upstream
//!   inputs, not domains of this machine. FeatureCore freshness is enforced by
//!   its own catalog check before this domain runs in a gate.
//! - `Derive` never writes; `Machine::Emit::<Domain>` is the only write path.

use std::path::{Path, PathBuf};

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

/// Input of the decision-policy domain: the Land root.
#[derive(Clone, Debug, Default)]
pub struct Input {
	pub Root:PathBuf,
}

impl Input {
	pub fn New(Root:impl Into<PathBuf>) -> Self { Input { Root:Root.into() } }
}

fn Read(Root:&Path, Relative:&str) -> Result<String, String> {
	let At = Root.join(Relative);

	std::fs::read_to_string(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))
}

fn Text(Value:&serde_json::Value, Key:&str) -> String {
	Value
		.get(Key)
		.and_then(serde_json::Value::as_str)
		.unwrap_or_default()
		.to_string()
}

fn Push_Part(Buffer:&mut Vec<u8>, Text:&str) {
	Buffer.extend_from_slice(&(Text.len() as u64).to_le_bytes());

	Buffer.extend_from_slice(Text.as_bytes());
}

/// Length-prefixed SHA-256 of the canonical decision rows.
pub fn Digest_Of(Output:&Output) -> String {
	let mut Buffer:Vec<u8> = Vec::new();

	Push_Part(&mut Buffer, Output.Schema.as_str());

	Push_Part(&mut Buffer, Output.Version.as_str());

	for Row in &Output.Decisions {
		Push_Part(
			&mut Buffer,
			&format!(
				"{}\t{}\t{}\t{}\t{}\t{}",
				Row.Kind,
				Row.Key,
				Row.Value,
				Row.Reason,
				Row.Provenance,
				match Row.Classified {
					true => "true",

					false => "false",
				}
			),
		);
	}

	Hosted::Digest::Bytes::Fn(&Buffer)
}

/// Derive the decision policy from `Root`.
///
/// # Errors
///
/// Returns a message naming the source when a fact or policy input cannot be
/// read or parsed.
pub fn Fn(Root:&Path) -> Result<Output, String> {
	let Protocol_Text = Read(Root, super::Model::Protocol_Fact)?;

	let Channel_Text = Read(Root, super::Model::Channel_Fact)?;

	let FeatureCore_Text = Read(Root, super::Model::FeatureCore_Fact)?;

	let Protocol:serde_json::Value = serde_json::from_str(&Protocol_Text)
		.map_err(|Cause| format!("{}: {Cause}", super::Model::Protocol_Fact))?;

	let Channels:serde_json::Value = serde_json::from_str(&Channel_Text)
		.map_err(|Cause| format!("{}: {Cause}", super::Model::Channel_Fact))?;

	let FeatureCore:serde_json::Value = serde_json::from_str(&FeatureCore_Text)
		.map_err(|Cause| {
			format!("{}: {Cause}", super::Model::FeatureCore_Fact)
		})?;

	let mut Decisions:Vec<Decision> = Vec::new();

	let mut Rpc_Stock:usize = 0;

	let mut Rpc_Mountain:usize = 0;

	let mut Rpc_Split:usize = 0;

	let mut Rpc_Unclassified:usize = 0;

	let mut Rpc_Methods:usize = 0;

	if let Some(Channel_Map) = Protocol
		.get("protocol")
		.and_then(|Each| Each.get("channels"))
		.and_then(serde_json::Value::as_object)
	{
		for (Channel, Channel_Value) in Channel_Map {
			let Some(Method_Map) = Channel_Value
				.get("methods")
				.and_then(serde_json::Value::as_object)
			else {
				continue;
			};

			for Method in Method_Map.keys() {
				let Base = Policy::Base_Method(Method);

				let (Owner, Reason, Rule, Classified) =
					Policy::Classify_Rpc_Owner(Channel, Method);

				match Owner {
					"StockRenderer" => Rpc_Stock += 1,

					"Mountain" => Rpc_Mountain += 1,

					"Split" => Rpc_Split += 1,

					_ => Rpc_Unclassified += 1,
				}

				Rpc_Methods += 1;

				Decisions.push(Decision {
					Kind:String::from("RpcOwner"),

					Key:format!("{Channel}.{Base}"),

					Value:Owner.to_string(),

					Reason:format!("{Rule}: {Reason}"),

					Provenance:format!(
						"vscode-protocol.json#protocol.channels.{Channel}.methods.{Method}"
					),

					Classified,
				});
			}
		}
	}

	let mut Operation_Classes:usize = 0;

	for Each in Policy::Operation_Class_Decisions() {
		Operation_Classes += 1;

		Decisions.push(Each);
	}

	let mut Features:usize = 0;

	let mut Capabilities:usize = 0;

	let mut Profile_Capabilities:usize = 0;

	if let Some(Rows) =
		FeatureCore.get("Features").and_then(serde_json::Value::as_array)
	{
		for Row in Rows {
			let ID = Text(Row, "ID");

			if ID.is_empty() {
				continue;
			}

			Features += 1;

			Decisions.push(Decision {
				Kind:String::from("Feature"),

				Key:ID,

				Value:Text(Row, "Strategy"),

				Reason:Text(Row, "Summary"),

				Provenance:String::from("FeatureCore.Features"),

				Classified:true,
			});
		}
	}

	if let Some(Rows) =
		FeatureCore.get("Capabilities").and_then(serde_json::Value::as_array)
	{
		for Row in Rows {
			let ID = Text(Row, "ID");

			if ID.is_empty() {
				continue;
			}

			Capabilities += 1;

			Decisions.push(Decision {
				Kind:String::from("Capability"),

				Key:ID,

				Value:Text(Row, "Default"),

				Reason:Text(Row, "Summary"),

				Provenance:String::from("FeatureCore.Capabilities"),

				Classified:true,
			});
		}
	}

	if let Some(Rows) =
		FeatureCore.get("Profiles").and_then(serde_json::Value::as_array)
	{
		for Row in Rows {
			let Profile = Text(Row, "Profile");

			let Some(Map) =
				Row.get("Capabilities").and_then(serde_json::Value::as_object)
			else {
				continue;
			};

			for (Capability, Value) in Map {
				let Value_Text = Value
					.as_str()
					.map(str::to_string)
					.unwrap_or_else(|| Value.to_string());

				Profile_Capabilities += 1;

				Decisions.push(Decision {
					Kind:String::from("ProfileCapability"),

					Key:format!("{Profile}.{Capability}"),

					Value:Value_Text,

					Reason:String::from(
						"profile capability tier resolved by FeatureCore",
					),

					Provenance:format!(
						"FeatureCore.Profiles.{Profile}.Capabilities.{Capability}"
					),

					Classified:true,
				});
			}
		}
	}

	Decisions.sort_by(|Left, Right| {
		(Left.Kind.as_str(), Left.Key.as_str())
			.cmp(&(Right.Kind.as_str(), Right.Key.as_str()))
	});

	let Unclassified = Decisions.iter().filter(|Each| !Each.Classified).count();

	let Summary = Summary {
		RpcMethods,

		RpcStockRenderer:Rpc_Stock,

		RpcMountain:Rpc_Mountain,

		RpcSplit:Rpc_Split,

		RpcUnclassified:Rpc_Unclassified,

		OperationClasses:Operation_Classes,

		Features,

		Capabilities,

		ProfileCapabilities:Profile_Capabilities,

		Total:Decisions.len(),

		Unclassified,
	};

	let mut Output = Output {
		Schema:String::from(super::Model::Schema),

		Domain:String::from(super::Model::Domain),

		Version:String::from(super::Model::Version),

		Decisions,

		Summary,

		Findings:Vec::new(),

		Digest:String::new(),
	};

	Output.Findings = Validate_Fn(&Output, false);

	Output.Digest = Digest_Of(&Output);

	Ok(Output)
}

/// Validate one derived output. `Strict = true` is the gate: any unclassified
/// row, duplicate key, empty provenance or summary drift is an `Error`.
pub fn Validate_Fn(Output:&Output, Strict:bool) -> Vec<Finding> {
	let mut Findings:Vec<Finding> = Vec::new();

	let mut Seen:std::collections::BTreeSet<(String, String)> =
		std::collections::BTreeSet::new();

	let mut Unclassified_Keys:Vec<String> = Vec::new();

	let mut Rpc_Count:usize = 0;

	for Row in &Output.Decisions {
		if !Seen.insert((Row.Kind.clone(), Row.Key.clone())) {
			Findings.push(Finding {
				Severity:String::from("Error"),

				Code:String::from("decision-duplicate"),

				Message:format!("duplicate decision {} {}", Row.Kind, Row.Key),

				Subject:Row.Key.clone(),
			});
		}

		if Row.Reason.trim().is_empty() || Row.Provenance.trim().is_empty() {
			Findings.push(Finding {
				Severity:String::from("Error"),

				Code:String::from("decision-empty-provenance"),

				Message:format!(
					"decision {} {} has an empty reason or provenance",
					Row.Kind, Row.Key
				),

				Subject:Row.Key.clone(),
			});
		}

		if Row.Kind == "RpcOwner" {
			Rpc_Count += 1;
		}

		if !Row.Classified {
			Unclassified_Keys.push(Row.Key.clone());
		}
	}

	if Output.Summary.Total != Output.Decisions.len()
		|| Output.Summary.RpcMethods != Rpc_Count
	{
		Findings.push(Finding {
			Severity:String::from("Error"),

			Code:String::from("decision-summary-drift"),

			Message:format!(
				"summary Total={} RpcMethods={} but rows={} rpcRows={}",
				Output.Summary.Total,
				Output.Summary.RpcMethods,
				Output.Decisions.len(),
				Rpc_Count
			),

			Subject:String::from("Summary"),
		});
	}

	if !Unclassified_Keys.is_empty() {
		let Sample = Unclassified_Keys
			.iter()
			.take(12)
			.cloned()
			.collect::<Vec<String>>()
			.join(", ");

		let Severity = match Strict {
			true => "Error",

			false => "Note",
		};

		Findings.push(Finding {
			Severity:String::from(Severity),

			Code:String::from("decision-unclassified"),

			Message:format!(
				"{} RPC methods have no explicit owner rule (first: {Sample}); strict gate rejects unclassified decisions",
				Unclassified_Keys.len()
			),

			Subject:String::from("RpcOwner"),
		});
	}

	Findings
}

/// The decision-policy derivation domain.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = super::Model::Output;

	const ID:&'static str = super::Model::Domain;

	const VERSION:&'static str = super::Model::Version;

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		use Hosted::Derivation::Incremental::Part;

		let Parts = [
			Part::Text(Self::ID),
			Part::Text(Self::VERSION),
			Part::Bare(Input.Root.join(super::Model::Protocol_Fact)),
			Part::Bare(Input.Root.join(super::Model::Channel_Fact)),
			Part::Bare(Input.Root.join(super::Model::FeatureCore_Fact)),
			Part::Bare(Input.Root.join(
				"Element/Maintain/Configuration/Source/DecisionPolicy/Policy.rs",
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
		Input:&Self::Input,

		Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Computed =
			Fn(&Input.Root).map_err(|Why| Error::Fn(Self::ID, Why))?;

		for Each in &Computed.Findings {
			let Severity = match Each.Severity.as_str() {
				"Error" => Hosted::Derivation::Severity::Error,

				"Warning" => Hosted::Derivation::Severity::Warning,

				_ => Hosted::Derivation::Severity::Note,
			};

			Context.Finding(
				Severity,
				Each.Code.as_str(),
				Each.Message.as_str(),
				Some(Each.Subject.as_str()),
			);
		}

		Ok(Computed)
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input:&Self::Input, Output:&Self::Output) -> Vec<Artifact> {
		Render::Artifacts(Input, Output)
	}
}
