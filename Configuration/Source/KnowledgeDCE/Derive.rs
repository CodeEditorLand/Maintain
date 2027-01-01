//! # KnowledgeDCE::Derive: the pure staged derivation over an already-ingested input
//!
//! ## Contract
//!
//! - `Fn(Root, Ingested, Option<&ServicesOutcome>) -> Result<Derived, String>`:
//!   derive the graph, decisions, five stage keys, plan, canonical
//!   `Land.Certificate/1` certificate, state, route-dispatch text and the
//!   seventeen invariants from an `Ingest::Ingested` value plus an optional
//!   services-stage outcome.
//! - The certificate is one `Hosted::Derivation::Certificate`: `Input`/`Key`
//!   are the shared Deriver key over `Contract::Fingerprint_Of`, `Inputs` are
//!   digest rows of the ingest map, `Stages` are the five keyed stages,
//!   `Invariants` are the seventeen rows and `Metadata` carries `PlanDigest`,
//!   `Counts` and `OutputSchema`.
//! - `MUST NOT` read or write files; `Run::Fn` is the I/O shell (ingest,
//!   services cache, artifact paths and atomic emit) and calls this function.
//! - `Derived` is `Clone`-able output for a shared Deriver adapter: callers
//!   ingest once, fingerprint `Ingested.Digests`, and derive from the same
//!   `Ingested` without a second ingest.
//!
//! ## Limits
//!
//! - The services stage itself is not pure (`ServiceGraph` reads the tree);
//!   callers pass its outcome in, or `None` for `--NoServices`.

use bbtree::unsync::BBTreeMap;

use serde_json::Value;

use ::Generator::KnowledgeDCE::{
	Contract::MachineVersion,
	JSON::{Canonical, Compact, Object, Pretty, SHA256, Text},
};

use super::{
	Decide::{DecideProfiles, Decisions},
	Graph::Graph,
	Ingest::Ingested,
	Plan::BuildPlan,
	Run::{Stage, Texts},
	Services::ServicesOutcome,
	Validate::{Fn as ValidatePlan, Invariant},
};

/// Everything the pure derivation produces.
#[derive(Clone, Debug)]
pub struct Derived {

	pub Plan:Value,

	pub Certificate:Value,

	pub State:Value,

	pub Texts:Texts,

	pub Invariants:Vec<Invariant>,

	pub Stages:Vec<Stage>,

	pub Graph:Graph,

	pub Decisions:Decisions,
}

/// Derive the plan, certificate, state and texts from an already-ingested
/// input.
pub fn Fn(
	Root:&std::path::Path,

	Ingested:&Ingested,

	Services:Option<&ServicesOutcome>,
) -> Result<Derived, String> {

	let Digest_Value = Value::Object(
		Ingested
			.Digests
			.iter()
			.map(|(Key, Digest)| (Key.clone(), Value::String(Digest.clone())))
			.collect(),
	);

	let IngestDigest = SHA256(&Canonical(&Digest_Value));

	let IngestKey = SHA256(&Canonical(&Value::Array(vec![
		Text(MachineVersion),

		Text("ingest"),

		Text(&IngestDigest),
	])));

	let Graph = Graph::Build(&Ingested.Values);

	let GraphDigest = Graph.Digest();

	let GraphKey = SHA256(&Canonical(&Value::Array(vec![
		Text(MachineVersion),

		Text("knowledge"),

		Text(&IngestKey),

		Text(&GraphDigest),
	])));

	let Decisions = DecideProfiles(&Graph, &Ingested.Values);

	let DecisionsDigest = Decisions.Digest();

	let DecisionsKey = SHA256(&Canonical(&Value::Array(vec![
		Text(MachineVersion),

		Text("decide"),

		Text(&GraphKey),

		Text(&DecisionsDigest),
	])));

	let ServicesDigest = match Services {
		Some(Outcome) => {
			let Result = Outcome.Result.clone().unwrap_or(Value::Null);

			let Error = Outcome
				.Error
				.as_ref()
				.map(|Each| Value::String(Each.clone()))
				.unwrap_or(Value::Null);

			SHA256(&Canonical(&Object(vec![
				("Result", Result),

				("Error", Error),
			])))
		},

		None => "skipped".to_string(),
	};

	let ServicesKey = match Services {
		Some(Outcome) => Outcome.Key.clone(),

		None => {
			SHA256(&Canonical(&Value::Array(vec![
				Text(MachineVersion),

				Text("services"),

				Text("skipped"),
			])))
		},
	};

	let Plan = BuildPlan(&Graph, &Decisions, Services);

	let PlanText = format!("{}\n", Compact(&Plan));

	let PlanDigest = SHA256(&PlanText);

	let RouteDispatchText =
		super::Render::RouteDispatch(&Ingested.Values, &Ingested.Digests);

	let PlanKey = SHA256(&Canonical(&Value::Array(vec![
		Text(MachineVersion),

		Text("plan"),

		Text(&DecisionsKey),

		Text(&ServicesKey),

		Text(&PlanDigest),
	])));

	let Invariants =
		ValidatePlan(&Graph, &Decisions, &Plan, &Ingested.Values, Services);

	let Stages:Vec<Stage> = vec![
		Stage { Name:"ingest".to_string(), Key:IngestKey, Digest:IngestDigest },

		Stage {
			Name:"knowledge".to_string(),

			Key:GraphKey,

			Digest:GraphDigest,
		},

		Stage {
			Name:"decide".to_string(),

			Key:DecisionsKey,

			Digest:DecisionsDigest,
		},

		Stage {
			Name:"services".to_string(),

			Key:ServicesKey,

			Digest:ServicesDigest,
		},

		Stage {
			Name:"plan".to_string(),

			Key:PlanKey,

			Digest:PlanDigest.clone(),
		},
	];

	let Summary = Plan.get("Summary").cloned().unwrap_or(Value::Null);

	let Plan_Services = Plan.get("Services").filter(|Each| Each.is_object());

	let Counts = Object(vec![
		("Profiles", Summary.get("Profiles").cloned().unwrap_or(Value::Null)),

		("Variants", Summary.get("Variants").cloned().unwrap_or(Value::Null)),

		(
			"Capabilities",

			Summary.get("Capabilities").cloned().unwrap_or(Value::Null),
		),

		(
			"TierExtras",

			Summary.get("TierExtras").cloned().unwrap_or(Value::Null),
		),

		(
			"SharedDefines",

			Summary.get("SharedDefines").cloned().unwrap_or(Value::Null),
		),

		(
			"DefinesPerProfile",

			Summary.get("DefinesPerProfile").cloned().unwrap_or(Value::Null),
		),

		(
			"RoutePrefixes",

			Summary.get("RoutePrefixes").cloned().unwrap_or(Value::Null),
		),

		(
			"PinnedPrefixes",

			Summary.get("PinnedPrefixes").cloned().unwrap_or(Value::Null),
		),

		(
			"PruneCandidates",

			Value::from(
				Plan_Services
					.and_then(|Each| Each.get("Unused"))
					.and_then(Value::as_array)
					.map(Vec::len)
					.unwrap_or(0) as u64,
			),
		),

		(
			"DisabledModules",

			Value::from(
				Plan_Services
					.and_then(|Each| Each.get("DisabledModules"))
					.and_then(Value::as_array)
					.map(Vec::len)
					.unwrap_or(0) as u64,
			),
		),

		(
			"DeadBranchProfiles",

			Summary.get("DeadBranchProfiles").cloned().unwrap_or(Value::Null),
		),

		(
			"DeadBranchVariants",

			Summary.get("DeadBranchVariants").cloned().unwrap_or(Value::Null),
		),
	]);

	let Fp =
		::Generator::KnowledgeDCE::Contract::Fingerprint_Of(&Ingested.Digests);

	let DeriverKey = Hosted::Derivation::Key::Of(&[
		Hosted::Derivation::MachineVersion.as_bytes(),

		::Generator::KnowledgeDCE::Contract::Domain_ID.as_bytes(),

		::Generator::KnowledgeDCE::Contract::Domain_Version.as_bytes(),

		Fp.As_Bytes(),
	]);

	let Inputs:Vec<Hosted::Certificate::DigestRow> = Ingested
		.Digests
		.iter()
		.map(|(Path, Digest)| {
			let Kind = match Path.contains('*') || Path.contains('?') {
				true => "Glob",

				false => "File",
			};

			let Bytes = match Kind == "Glob" {
				true => 0,

				false => {
					std::fs::metadata(Root.join(Path))
						.map(|Each| Each.len())
						.unwrap_or(0)
				},
			};

			Hosted::Certificate::DigestRow {
				Path:Path.clone(),
				Kind:Kind.to_string(),
				SHA256:Digest.clone(),
				Bytes,
				Policy:String::new(),
			}
		})
		.collect();

	let mut Metadata = BBTreeMap::new();

	Metadata.insert(String::from("Counts"), Counts.clone());

	Metadata
		.insert(String::from("PlanDigest"), Value::String(PlanDigest.clone()));

	Metadata.insert(
		String::from("OutputSchema"),

		Value::String(
			::Generator::KnowledgeDCE::Contract::Output_Schema.to_string(),
		),
	);

	let Generator = Hosted::Provenance::Emit::Generator::New(
		::Generator::KnowledgeDCE::Contract::Generator,

		::Generator::KnowledgeDCE::Contract::Domain_Version,

		::Generator::KnowledgeDCE::Contract::Domain_ID,

		::Generator::KnowledgeDCE::Contract::Regen,
	)
	.With_Policy(::Generator::KnowledgeDCE::Contract::Policy);

	let mut Canonical =
		Hosted::Provenance::Emit::Draft(&Generator, &DeriverKey, &[]);

	Hosted::Provenance::Emit::Attach(&Generator, &mut Canonical);

	Canonical.Stages = Stages
		.iter()
		.map(|Each| {
			Hosted::Certificate::Stage {
				Name:Each.Name.clone(),
				Key:Each.Key.clone(),
				Digest:Each.Digest.clone(),
			}
		})
		.collect();

	Canonical.Inputs = Inputs;

	Canonical.Outputs = vec![
		Hosted::Certificate::DigestRow::From_Bytes(
			::Generator::KnowledgeDCE::Contract::RouteDispatchGenerated,

			"File",

			RouteDispatchText.as_bytes(),
		)
		.With_Policy(::Generator::KnowledgeDCE::Contract::Policy),
	];

	Canonical.Invariants = Invariants
		.iter()
		.map(|Each| {
			Hosted::Certificate::Invariant {
				ID:Each.ID.clone(),
				Ok:Each.Ok,
				Detail:Each.Detail.clone(),
			}
		})
		.collect();

	Canonical.Metadata = Metadata;

	let CertificateText = Hosted::Provenance::Emit::JSON(&Canonical)?;

	let Certificate:Value = serde_json::from_str(&CertificateText)
		.map_err(|Why| format!("certificate value: {Why}"))?;

	let CertificateDigest = SHA256(&CertificateText);

	let State_Services = match Services {
		Some(Outcome) => {
			Object(vec![
				("Key", Value::String(Outcome.Key.clone())),

				("Result", Outcome.Result.clone().unwrap_or(Value::Null)),
			])
		},

		None => Value::Null,
	};

	let State = Object(vec![
		("Version", Value::String(MachineVersion.to_string())),

		("Stages", Value::Array(Stages.iter().map(Stage::JSON).collect())),

		("PlanDigest", Value::String(PlanDigest.clone())),

		("CertificateDigest", Value::String(CertificateDigest.clone())),

		("Services", State_Services),
	]);

	let Texts = Texts {
		Plan:PlanText,

		Certificate:CertificateText,

		State:Pretty(&State),

		RouteDispatch:RouteDispatchText,
	};

	Ok(Derived {
		Plan,
		Certificate,
		State,
		Texts,
		Invariants,
		Stages,
		Graph,
		Decisions,
	})
}
