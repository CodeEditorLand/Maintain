//! # Derivation::KnowledgeDCE: the knowledge-DCE machine as a shared typed domain
//!
//! ## Contract
//!
//! - `Input::New(Root)`: the Land root the DCE machine reads plus two lazily
//!   initialized snapshots owned by that input value: the digest map
//!   (`Generator::KnowledgeDCE::Digest::Digests_Only`) used by `Fingerprint`,
//!   and the full `Ingest::Ingested` (values + digests) used by `Derive`. When
//!   the opt-in incremental cache is disabled (the default), `Fingerprint` runs
//!   the full ingest exactly as before and `Derive` reuses that one snapshot.
//!   When it is enabled, `Fingerprint` only computes the digest map through the
//!   metadata-validated file-digest cache (no reads for unchanged files) and a
//!   memory/persistent cache hit never runs the full ingest; a miss runs it
//!   once in `Derive`. Construct a fresh `Input` for every lookup that must
//!   observe changed sources; reusing one input value reuses its snapshots and
//!   key.
//! - `Output`: adapter-owned typed projection of
//!   `KnowledgeDCE::Run::RunOutcome` (`Ok`, `Plan`, `Certificate`, `State`,
//!   `Texts`, typed `Invariants`, `Stages`, `Services`), with `Plan` kept as
//!   the owner's sorted-key JSON value for byte parity.
//! - `Fingerprint` folds the exact `KnowledgeDCE::Ingest::Digests` map (the
//!   certificate's `Inputs`) through `KnowledgeDCE::Contract::Fingerprint_Of`,
//!   the same helper `KnowledgeDCE::Derive::Fn` uses to stamp the canonical
//!   certificate key; no absolute root enters the key.
//! - `Derive` calls `KnowledgeDCE::Run::Fn_Ingested(Root, Options { Write:
//!   false, Services:true }, Ingested)` with the snapshot `Fingerprint` already
//!   digested; it never writes and never ingests again. `Artifacts` maps
//!   `Texts` to the two output paths (`Certificate.json` and the generated
//!   `RouteDispatch.ts`) for `Machine::Emit`; the plan/state are published as
//!   typed `Derived::KnowledgeDCEPlan` / `Derived::KnowledgeDCEState` rows to
//!   `Target/Knowledge.redb` by `KnowledgeDCE::Rows::Publish`, never as JSON
//!   artifacts.
//! - `Provenance` copies the canonical certificate fields rendered by
//!   `KnowledgeDCE::Derive::Fn` (`Generator`, `Stages`, `Inputs`, `Outputs`,
//!   `Invariants`, `Regen`, `Policy`, `Metadata`) onto the engine certificate,
//!   so `Outcome.Certificate` and `Certificate.json` are one document.
//! - `Encode`/`Decode` persist the typed output; a persistent hit returns the
//!   typed result without running the DCE stages.
//!
//! ## Limits
//!
//! - With the incremental cache enabled, `Fingerprint` computes the digest map
//!   without parsing; the expensive ingest parse, graph/decide/services/ plan
//!   stages run only on a miss. The services stage itself is not part of the
//!   snapshot: on a miss it still reads the ServiceGraph trees and the previous
//!   typed state rows.
//! - `Plan`/`Certificate`/`State` stay `serde_json::Value` until the
//!   KnowledgeDCE owner exposes typed equivalents; the adapter does not
//!   re-shape their sorted keys.

use std::{
	path::PathBuf,
	sync::{Arc, OnceLock},
};

use bbtree::unsync::BBTreeMap;
use Hosted::Derivation::{
	Artifact,
	Context,
	Domain as DerivationDomain,
	Error,
	Fingerprint,
};
use serde_json::Value;

/// Typed input of the KnowledgeDCE derivation.
#[derive(Clone)]
pub struct Input {
	pub Root: PathBuf,

	Snapshot:
		Arc<OnceLock<Result<crate::KnowledgeDCE::Ingest::Ingested, String>>>,

	Digests: Arc<OnceLock<Result<BBTreeMap<String, String>, String>>>,
}

impl Input {
	/// Create an input for `Root`; no ingest happens until the input is first
	/// fingerprinted or derived.
	pub fn New(Root: impl Into<PathBuf>) -> Self {
		Input {
			Root: Root.into(),

			Snapshot: Arc::new(OnceLock::new()),

			Digests: Arc::new(OnceLock::new()),
		}
	}

	/// Number of ingest passes this input value has performed: `0` before its
	/// first use, then exactly `1` for the rest of its lifetime. A digest-only
	/// pass (incremental cache enabled) counts as the one pass; the full
	/// ingest may never run when the machine hits its memo or store.
	pub fn Ingest_Count(&self) -> usize {
		usize::from(
			self.Snapshot.get().is_some() || self.Digests.get().is_some(),
		)
	}

	/// The one ingest shared by `Fingerprint` and `Derive`.
	fn Ingested(
		&self,
	) -> Result<&crate::KnowledgeDCE::Ingest::Ingested, Error> {
		match self
			.Snapshot
			.get_or_init(|| crate::KnowledgeDCE::Ingest::Fn(&self.Root))
		{
			Ok(Ingested) => Ok(Ingested),

			Err(Why) => {
				Err(Error::Fn(<Domain as DerivationDomain>::ID, Why.clone()))
			},
		}
	}

	/// The one digest-only pass shared by repeated `Fingerprint` calls on this
	/// input value (only used when the incremental cache is enabled).
	fn Digest_Map(&self) -> Result<&BBTreeMap<String, String>, Error> {
		match self.Digests.get_or_init(|| {
			::Generator::KnowledgeDCE::Digest::Digests_Only(&self.Root)
		}) {
			Ok(Digests) => Ok(Digests),

			Err(Why) => {
				Err(Error::Fn(<Domain as DerivationDomain>::ID, Why.clone()))
			},
		}
	}
}

impl std::fmt::Debug for Input {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Input")
			.field("Root", &self.Root)
			.field("Ingest_Count", &self.Ingest_Count())
			.finish()
	}
}

impl PartialEq for Input {
	/// Identity is the root, matching the previous `Input { Root }` contract;
	/// the snapshot is a per-value memo, not part of equality.
	fn eq(&self, Other: &Self) -> bool { self.Root == Other.Root }
}

impl Eq for Input {}

/// One typed structural invariant row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Invariant {
	pub ID: String,

	pub Ok: bool,

	pub Detail: String,
}

/// One typed keyed-stage row.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Stage {
	pub Name: String,

	pub Key: String,

	pub Digest: String,
}

/// The rendered texts of the four DCE artifacts.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Texts {
	pub Plan: String,

	pub Certificate: String,

	pub State: String,

	pub RouteDispatch: String,
}

/// The compact services-stage result when present.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Services {
	pub Key: String,

	pub Result: Option<Value>,

	pub Error: Option<String>,
}

/// Typed in-memory output of the KnowledgeDCE derivation.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Output {
	pub Ok: bool,

	pub Plan: Value,

	pub Certificate: Value,

	pub State: Value,

	pub Texts: Texts,

	pub Invariants: Vec<Invariant>,

	pub Stages: Vec<Stage>,

	pub Services: Option<Services>,
}

/// The KnowledgeDCE domain registered with `Hosted::Derivation`.
pub struct Domain;

impl DerivationDomain for Domain {
	type Input = Input;

	type Output = Output;

	const ID: &'static str = ::Generator::KnowledgeDCE::Contract::Domain_ID;

	const VERSION: &'static str =
		::Generator::KnowledgeDCE::Contract::Domain_Version;

	fn Fingerprint(Input: &Self::Input) -> Result<Fingerprint, Error> {
		if Hosted::Derivation::Incremental::Enabled() {
			let Bytes = serde_json::to_vec(Input.Digest_Map()?)
				.map_err(|Why| Error::Input("Fingerprint", Why.to_string()))?;

			let Parts = [
				Hosted::Derivation::Incremental::Part::Text(
					<Domain as DerivationDomain>::ID,
				),
				Hosted::Derivation::Incremental::Part::Text(
					<Domain as DerivationDomain>::VERSION,
				),
				Hosted::Derivation::Incremental::Part::Bytes(Bytes),
			];

			return Hosted::Derivation::Incremental::Fingerprint_Of(
				<Domain as DerivationDomain>::ID,
				<Domain as DerivationDomain>::VERSION,
				&Input.Root.to_string_lossy(),
				&Parts,
			);
		}

		let Ingested = Input.Ingested()?;

		Ok(::Generator::KnowledgeDCE::Contract::Fingerprint_Of(
			&Ingested.Digests,
		))
	}

	fn Derive(
		Input: &Self::Input,

		_Context: &Context<'_>,
	) -> Result<Self::Output, Error> {
		let Ingested = Input.Ingested()?;

		let Outcome = crate::KnowledgeDCE::Run::Fn_Ingested(
			&Input.Root,
			&crate::KnowledgeDCE::Run::Options { Write: false, Services: true },
			Ingested,
		)
		.map_err(|Why| Error::Fn(Self::ID, Why))?;

		let Services = Outcome.Services.map(|Each| {
			Services { Key: Each.Key, Result: Each.Result, Error: Each.Error }
		});

		let Invariants = Outcome
			.Invariants
			.into_iter()
			.map(|Each| {
				Invariant { ID: Each.ID, Ok: Each.Ok, Detail: Each.Detail }
			})
			.collect();

		let Stages = Outcome
			.Stages
			.into_iter()
			.map(|Each| {
				Stage { Name: Each.Name, Key: Each.Key, Digest: Each.Digest }
			})
			.collect();

		let Texts = Texts {
			Plan: Outcome.Texts.Plan,

			Certificate: Outcome.Texts.Certificate,

			State: Outcome.Texts.State,

			RouteDispatch: Outcome.Texts.RouteDispatch,
		};

		Ok(Output {
			Ok: Outcome.Ok,
			Plan: Outcome.Plan,
			Certificate: Outcome.Certificate,
			State: Outcome.State,
			Texts,
			Invariants,
			Stages,
			Services,
		})
	}

	fn Encode(Output: &Self::Output) -> Option<Vec<u8>> {
		serde_json::to_vec(Output).ok()
	}

	fn Decode(Bytes: &[u8]) -> Option<Self::Output> {
		serde_json::from_slice(Bytes).ok()
	}

	fn Artifacts(Input: &Self::Input, Output: &Self::Output) -> Vec<Artifact> {
		let ArtifactRoot = crate::KnowledgeDCE::Run::Artifact_Root(&Input.Root);

		vec![
			Artifact::New(
				ArtifactRoot.join("Certificate.json"),
				Output.Texts.Certificate.clone(),
			),
			Artifact::New(
				::Generator::KnowledgeDCE::Contract::Join(
					&Input.Root,
					::Generator::KnowledgeDCE::Contract::RouteDispatchGenerated,
				),
				Output.Texts.RouteDispatch.clone(),
			),
		]
	}

	fn Provenance(
		_Input: &Self::Input,

		Output: &Self::Output,

		Certificate: &mut Hosted::Derivation::Certificate,
	) {
		if let Ok(Parsed) =
			Hosted::Certificate::Parse(&Output.Texts.Certificate)
		{
			Hosted::Certificate::Attach(Certificate, &Parsed);
		}
	}
}
