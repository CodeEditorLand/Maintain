//! # KnowledgeDCE::Run: run the whole knowledge-driven DCE machine
//!
//! ## Contract
//!
//! - `Fn(Root, Options) -> Result<RunOutcome, String>`: the I/O shell of the
//!   machine: ingest the sources once, run the services stage, call the pure
//!   `Derive::Fn(Ingested, Services)` for the five keyed stages, then emit
//!   `Plan.json`, `Certificate.json`, `State.json` and the generated
//!   `RouteDispatch.ts`.
//! - `Fn_Ingested(Root, Options, Ingested) -> Result<RunOutcome, String>`: the
//!   same shell over a snapshot the caller already ingested (the shared
//!   `Derivation::KnowledgeDCE::Input` uses it so `Fingerprint` and `Derive`
//!   share one ingest); it reads only the previous `State.json` cache, never
//!   the DCE sources, and returns the same `RunOutcome` as `Fn`.
//! - `Write:true` stages every changed artifact through the shared
//!   `Hosted::File::Transaction` primitive (sibling temporaries, journaled
//!   all-or-nothing rename, `State.json` last as the logical commit marker); a
//!   failure leaves every destination at its previous bytes. `Write:false`
//!   writes nothing and is a pure in-memory derivation.
//! - `StageKey = sha256(Canonical([MachineVersion, stage, ...inputDigests,
//!   predecessorKey]))`; the `plan` stage digest is the SHA-256 of the compact
//!   `Plan.json` text, and `Certificate.PlanDigest` equals it.
//! - `State.json` carries the stage keys, the plan/certificate digests and the
//!   content-addressed service-graph cache (`Services: {Key, Result}` or null).
//!
//! ## Limits
//!
//! - Does not run the route resolver; it evaluates the tier/define/dispatch
//!   consequences from the generated mirrors and the Rust tables.
//! - Service pruning is a plan (candidates + disabled impact); it does not
//!   mutate Rest's `Disable::Witness` or the compile pipeline.
//! - A write failure is returned as an error; a failed invariant is reported in
//!   `Ok` and in the certificate, not as an error.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use serde_json::Value;

use super::{
	Contract::{ArtifactDirectory, Join, RouteDispatchGenerated},
	Decide::{DecideProfiles, Decisions},
	Graph::Graph,
	Ingest::Ingested,
	Services::ServicesOutcome,
	Validate::Invariant,
};

/// Run options: `Write` (default true) and `Services` (default true).
#[derive(Clone, Debug)]
pub struct Options {
	pub Write:bool,

	pub Services:bool,
}

impl Default for Options {
	fn default() -> Self { Options { Write:true, Services:true } }
}

/// One keyed stage record.
#[derive(Clone, Debug)]
pub struct Stage {
	pub Name:String,

	pub Key:String,

	pub Digest:String,
}

impl Stage {
	pub fn JSON(&self) -> Value {
		super::JSON::Object(vec![
			("Name", Value::String(self.Name.clone())),
			("Key", Value::String(self.Key.clone())),
			("Digest", Value::String(self.Digest.clone())),
		])
	}
}

/// The emitted text of every artifact.
#[derive(Clone, Debug)]
pub struct Texts {
	pub Plan:String,

	pub Certificate:String,

	pub State:String,

	pub RouteDispatch:String,
}

/// The absolute path of every artifact.
#[derive(Clone, Debug)]
pub struct Paths {
	pub Plan:PathBuf,

	pub Certificate:PathBuf,

	pub State:PathBuf,

	pub RouteDispatch:PathBuf,
}

/// Whether each artifact was written on this run.
#[derive(Clone, Debug, Default)]
pub struct Written {
	pub Plan:bool,

	pub Certificate:bool,

	pub State:bool,

	pub RouteDispatch:bool,
}

/// The complete result of one machine run.
pub struct RunOutcome {
	pub Root:PathBuf,

	pub Ok:bool,

	pub Plan:Value,

	pub Certificate:Value,

	pub State:Value,

	pub Texts:Texts,

	pub Paths:Paths,

	pub Written:Written,

	pub Invariants:Vec<Invariant>,

	pub Stages:Vec<Stage>,

	pub Services:Option<ServicesOutcome>,

	pub Graph:Graph,

	pub Decisions:Decisions,

	pub Ingested:Ingested,
}

/// Read the previous content-addressed state, if any.
pub fn ReadState(Root:&Path) -> Option<Value> {
	let Path = Join(Root, &format!("{ArtifactDirectory}/State.json"));

	let Text = std::fs::read_to_string(Path).ok()?;

	serde_json::from_str(&Text).ok()
}

/// Run the whole machine.
///
/// # Errors
///
/// Returns a message naming the source path when an input cannot be read or
/// parsed, or when an artifact cannot be staged or committed.
pub fn Fn(Root:&Path, Options:&Options) -> Result<RunOutcome, String> {
	let Previous = ReadState(Root);

	let Ingested = super::Ingest::Fn(Root)?;

	Prepared(Root, Options, Previous, &Ingested)
}

/// Run the machine over an already-ingested snapshot.
///
/// The caller owns the single ingest (`Ingest::Fn` or the shared
/// `Derivation::KnowledgeDCE::Input` snapshot); this shell reads only the
/// previous `State.json` cache, runs the services stage and the pure
/// derivation over `Ingested`, and stages/commits artifacts according to
/// `Options.Write`. `Fn` delegates here after its one ingest, so both entry
/// points produce the same `RunOutcome` for the same snapshot.
///
/// # Errors
///
/// Returns a message naming the source path when a fact table or profile
/// environment cannot be parsed, or when an artifact cannot be staged or
/// committed.
pub fn Fn_Ingested(
	Root:&Path,

	Options:&Options,

	Ingested:&Ingested,
) -> Result<RunOutcome, String> {
	let Previous = ReadState(Root);

	Prepared(Root, Options, Previous, Ingested)
}

/// The machine body once the previous state and the ingest snapshot exist.
fn Prepared(
	Root:&Path,

	Options:&Options,

	Previous:Option<Value>,

	Ingested:&Ingested,
) -> Result<RunOutcome, String> {
	let Graph = Graph::Build(&Ingested.Values);

	let Decisions = DecideProfiles(&Graph, &Ingested.Values);

	let Services = match Options.Services {
		true => {
			Some(super::Services::Analyze(
				Root,
				Ingested,
				&Decisions,
				Previous.as_ref(),
			))
		},

		false => None,
	};

	let Derived = super::Derive::Fn(Root, Ingested, Services.as_ref())?;

	let super::Derive::Derived {
		Plan,

		Certificate,

		State,

		Texts,

		Invariants,

		Stages,

		Graph,

		Decisions,
	} = Derived;

	let ArtifactRoot = Join(Root, ArtifactDirectory);

	let Paths = Paths {
		Plan:ArtifactRoot.join("Plan.json"),

		Certificate:ArtifactRoot.join("Certificate.json"),

		State:ArtifactRoot.join("State.json"),

		RouteDispatch:Join(Root, RouteDispatchGenerated),
	};

	let Written = match Options.Write {
		true => Write_All(&Paths, &Texts)?,

		false => Written::default(),
	};

	let Passed = Invariants.iter().all(|Each| Each.Ok);

	Ok(RunOutcome {
		Root:Root.to_path_buf(),
		Ok:Passed,
		Plan,
		Certificate,
		State,
		Texts,
		Paths,
		Written,
		Invariants,
		Stages,
		Services,
		Graph,
		Decisions,
		Ingested:Ingested.clone(),
	})
}

/// A helper for callers that want the artifact directory under a root.
pub fn Artifact_Root(Root:&Path) -> PathBuf { Join(Root, ArtifactDirectory) }

/// A helper for callers that want the digest map as a JSON value.
pub fn Digests_JSON(Digests:&BTreeMap<String, String>) -> Value {
	super::JSON::StrMap(Digests)
}

/// Write every changed artifact together: stage all changed texts to sibling
/// temporary files through `Hosted::File::Transaction`, then rename them into
/// place (`State.json` last, so the state file remains the logical commit
/// marker). A failure rolls every destination back to its previous bytes and
/// removes the staged temporaries.
fn Write_All(Paths:&Paths, Texts:&Texts) -> Result<Written, String> {
	let Candidates:[(&Path, &str, &str); 4] = [
		(&Paths.Plan, &Texts.Plan, "Plan"),
		(&Paths.Certificate, &Texts.Certificate, "Certificate"),
		(&Paths.RouteDispatch, &Texts.RouteDispatch, "RouteDispatch"),
		(&Paths.State, &Texts.State, "State"),
	];

	let mut Transaction = Hosted::File::Transaction::Transaction::New();

	for (Dest, Text, _) in Candidates {
		Transaction
			.Stage_Text(Dest, Text)
			.map_err(|Why| format!("{}: {Why}", Dest.display()))?;
	}

	let Report = Transaction.Commit().map_err(|Failure| Failure.Message)?;

	let mut Written = Written::default();

	for ((_, _, Name), Entry) in Candidates.iter().zip(Report.Entries) {
		if Entry.State != Hosted::File::Transaction::Entry_State::Committed {
			continue;
		}

		match *Name {
			"Plan" => Written.Plan = true,

			"Certificate" => Written.Certificate = true,

			"RouteDispatch" => Written.RouteDispatch = true,

			"State" => Written.State = true,

			_ => {},
		}
	}

	Ok(Written)
}
