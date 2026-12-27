//! # Derivation::KnowledgeDce: the knowledge-DCE machine as a shared typed domain
//!
//! ## Contract
//!
//! - `Input { Root }`: the Land root the DCE machine reads.
//! - `Output`: adapter-owned typed projection of
//!   `KnowledgeDce::Run::RunOutcome` (`Ok`, `Plan`, `Certificate`, `State`,
//!   `Texts`, typed `Invariants`, `Stages`, `Services`), with `Plan` kept as
//!   the owner's sorted-key JSON value for byte parity.
//! - `Fingerprint` folds the exact `KnowledgeDce::Ingest::Digests` map (the
//!   certificate's `Inputs`) through `KnowledgeDce::Contract::Fingerprint_Of`,
//!   the same helper `KnowledgeDce::Derive::Fn` uses to stamp the canonical
//!   certificate key; no absolute root enters the key.
//! - `Derive` calls `KnowledgeDce::Run::Fn(Root, Options { Write:false,
//!   Services:true })`; it never writes. `Artifacts` maps `Texts` to the same
//!   four output paths for `Machine::Emit`.
//! - `Provenance` copies the canonical certificate fields rendered by
//!   `KnowledgeDce::Derive::Fn` (`Generator`, `Stages`, `Inputs`, `Outputs`,
//!   `Invariants`, `Regen`, `Policy`, `Metadata`) onto the engine certificate,
//!   so `Outcome.Certificate` and `Certificate.json` are one document.
//! - `Encode`/`Decode` persist the typed output; a persistent hit returns the
//!   typed result without running the DCE stages.
//!
//! ## Limits
//!
//! - `Fingerprint` currently calls `KnowledgeDce::Ingest::Fn` to obtain the
//!   digest map, so a cache lookup still ingests (reads/parses) the sources;
//!   the expensive graph/decide/services/plan stages are skipped on a hit. A
//!   future `KnowledgeDce::Derive(&Values)` entry point can remove the
//!   duplicate ingest without changing this adapter's public contract.
//! - `Plan`/`Certificate`/`State` stay `serde_json::Value` until the
//!   KnowledgeDce owner exposes typed equivalents; the adapter does not
//!   re-shape their sorted keys.

use std::path::PathBuf;

use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};
use serde_json::Value;

/// Typed input of the KnowledgeDce derivation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Input {
	pub Root:PathBuf,
}

/// One typed structural invariant row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Invariant {
	pub Id:String,

	pub Ok:bool,

	pub Detail:String,
}

/// One typed keyed-stage row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Stage {
	pub Name:String,

	pub Key:String,

	pub Digest:String,
}

/// The rendered texts of the four DCE artifacts.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Texts {
	pub Plan:String,

	pub Certificate:String,

	pub State:String,

	pub RouteDispatch:String,
}

/// The compact services-stage result when present.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Services {
	pub Key:String,

	pub Result:Option<Value>,

	pub Error:Option<String>,
}

/// Typed in-memory output of the KnowledgeDce derivation.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	pub Ok:bool,

	pub Plan:Value,

	pub Certificate:Value,

	pub State:Value,

	pub Texts:Texts,

	pub Invariants:Vec<Invariant>,

	pub Stages:Vec<Stage>,

	pub Services:Option<Services>,
}

/// The KnowledgeDce domain registered with `Hosted::Derivation`.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID:&'static str = crate::KnowledgeDce::Contract::Domain_Id;

	const VERSION:&'static str = crate::KnowledgeDce::Contract::Domain_Version;

	fn Fingerprint(Input:&Self::Input) -> Result<Fingerprint, Error> {
		let Ingested = crate::KnowledgeDce::Ingest::Fn(&Input.Root)
			.map_err(|Why| Error::Fn(Self::ID, Why))?;

		Ok(crate::KnowledgeDce::Contract::Fingerprint_Of(&Ingested.Digests))
	}

	fn Derive(
		Input:&Self::Input,
		_Context:&Context<'_>,
	) -> Result<Self::Output, Error> {
		let Outcome = crate::KnowledgeDce::Run::Fn(
			&Input.Root,
			&crate::KnowledgeDce::Run::Options { Write:false, Services:true },
		)
		.map_err(|Why| Error::Fn(Self::ID, Why))?;

		let Services = Outcome.Services.map(|Each| {
			Services { Key:Each.Key, Result:Each.Result, Error:Each.Error }
		});

		let Invariants = Outcome
			.Invariants
			.into_iter()
			.map(|Each| {
				Invariant { Id:Each.Id, Ok:Each.Ok, Detail:Each.Detail }
			})
			.collect();

		let Stages = Outcome
			.Stages
			.into_iter()
			.map(|Each| {
				Stage { Name:Each.Name, Key:Each.Key, Digest:Each.Digest }
			})
			.collect();

		let Texts = Texts {
			Plan:Outcome.Texts.Plan,
			Certificate:Outcome.Texts.Certificate,
			State:Outcome.Texts.State,
			RouteDispatch:Outcome.Texts.RouteDispatch,
		};

		Ok(Output {
			Ok:Outcome.Ok,
			Plan:Outcome.Plan,
			Certificate:Outcome.Certificate,
			State:Outcome.State,
			Texts,
			Invariants,
			Stages,
			Services,
		})
	}

	fn Encode(Output:&Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes:&[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input:&Self::Input, Output:&Self::Output) -> Vec<Artifact> {
		let ArtifactRoot = crate::KnowledgeDce::Run::Artifact_Root(&Input.Root);

		vec![
			Artifact::New(
				ArtifactRoot.join("Plan.json"),
				Output.Texts.Plan.clone(),
			),
			Artifact::New(
				ArtifactRoot.join("Certificate.json"),
				Output.Texts.Certificate.clone(),
			),
			Artifact::New(
				ArtifactRoot.join("State.json"),
				Output.Texts.State.clone(),
			),
			Artifact::New(
				crate::KnowledgeDce::Contract::Join(
					&Input.Root,
					crate::KnowledgeDce::Contract::RouteDispatchGenerated,
				),
				Output.Texts.RouteDispatch.clone(),
			),
		]
	}

	fn Provenance(
		_Input:&Self::Input,
		Output:&Self::Output,
		Certificate:&mut Hosted::Derivation::Certificate,
	) {
		if let Ok(Parsed) =
			Hosted::Certificate::Parse(&Output.Texts.Certificate)
		{
			Hosted::Certificate::Attach(Certificate, &Parsed);
		}
	}
}
