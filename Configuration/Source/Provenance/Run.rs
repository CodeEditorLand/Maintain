//! # Provenance::Run: write or check the provenance manifest through the shared Deriver
//!
//! ## Contract
//!
//! - `Fn(Root, Check) -> Result<Outcome, String>`: derive the provenance
//!   manifest through `Hosted::Derivation::Machine`:
//!   - `Check == false`: publishes the typed `Derived::ProvenanceLedger` rows
//!     to `Target/Knowledge.redb` only when they differ, and publishes the
//!     typed `Derived::GenerationRegistry` rows (`Registry::Projection`) so
//!     cross-Element consumers read the generation ledger from the store;
//!   - `Check == true`: `Machine::Derive::<Domain>` computes the fresh manifest
//!     without writing, then `Check::Fn_With` compares it with the stored rows
//!     and `Manifest::Read_With` reads the stored manifest, both from one
//!     verified `Store::Derived::Read::Snapshot`; it adds `ManifestStale` when
//!     the stored manifest differs from the fresh derivation. The check is
//!     guarded by the shared `Validate::Incremental` pass-outcome ledger keyed
//!     by the shared Deriver's base key, the stored manifest content digest and
//!     the provenance authority/checker vocabulary: an unchanged prior pass is
//!     reused without re-running `Check::Fn_With`, and only a pass with zero
//!     findings is recorded.
//! - `Outcome` exposes the typed manifest, its rendered text, the shared
//!   Deriver's `Key`, `Input_Key` and `Certificate` so callers never parse a
//!   projection; `Outcome.Shards` carries the per-shard verification results
//!   (`Provenance::Shard::Verify`) on a check run so callers and reports
//!   surface them beside the findings.
//! - `Prune_Outcomes(Root)`: one bounded `Prune_With_Dead_Except` pass over the
//!   provenance verification namespaces (`maintain-provenance-shard`,
//!   `maintain-provenance-check`, `maintain-provenance-certificate`): active
//!   shard names (`Provenance::Shard::Active_Names` / `Removed`), the single
//!   `check` slot and registry certificate generator IDs are kept while
//!   retired/corrupt/excess rows are evicted in the same pass. `Fn` calls it
//!   once after an ok non-bypass run, emitting one `Maintain.Verify.CachePrune`
//!   record and one `Last_Prune` snapshot; other verification namespaces stay
//!   with their owning callers.
//!
//! ## Limits
//!
//! - Writes only the typed provenance rows; each generator owns its artifacts.

use std::path::{Path, PathBuf};

use Hosted::Derivation::Certificate;
use ::Generator::Provenance::Model::Manifest::ModelManifest as Manifest;

use super::Check::Finding;

/// One provenance run result.
#[derive(Debug, Clone)]
pub struct Outcome {
	/// Land repository root.
	pub Root: PathBuf,

	/// Typed manifest value.
	pub Manifest: Manifest,

	/// Rendered manifest text.
	pub Text: String,

	/// Whether the write run changed the manifest on disk.
	pub Changed: bool,

	/// Findings from the check run; empty after a write run.
	pub Findings: Vec<Finding>,

	/// Final shared-Deriver key.
	pub Key: String,

	/// Base shared-Deriver input key.
	pub Input_Key: String,

	/// Shared-Deriver certificate for this run.
	pub Certificate: Certificate,

	/// Whether this was a check run.
	pub Check: bool,

	/// Per-shard verification results from `Provenance::Shard::Verify` on a
	/// check run (empty on a write run and when the store file is absent).
	pub Shards: Vec<super::Shard::Shard_Result>,
}

fn Groups(Manifest: &Manifest) -> usize {
	Manifest.Generators.len() + Manifest.Artifacts.len()
}

/// Stage-cache namespace of the provenance write stage.
pub const Stage_Namespace: &str = "maintain-provenance";

/// Stage-cache slot name of the provenance write stage.
pub const Stage_Name: &str = "write";

/// Declared section outputs of the provenance write stage.
pub const Stage_Outputs: &[&str] =
	&[Contract::Manifest_Relative, Contract::Ledger_Relative];

/// Generator identity of the provenance write stage.
pub fn Stage_Generator() -> String {
	format!("{}@{}", Contract::Domain_ID, Contract::Domain_Version)
}

type Run_Result = (
	Result<Outcome, String>,
	Hosted::Stage::Cache_Status,
	Hosted::Stage::Why_Rebuilt,
	Option<String>,
	Option<String>,
);

/// Write or check the provenance manifest.
///
/// The write run is wrapped by the shared content-addressed stage cache: the
/// input digest is the shared Deriver's base key for the provenance domain
/// (the fingerprint of the canonical manifest text), the generator is
/// `Maintain.Provenance@<domain version>` and the configuration folds the
/// stage, manifest schema and domain id. A hit requires the recorded
/// `Target/Knowledge.redb#DerivedProvenanceLedger` and
/// `Target/Knowledge.redb#DerivedGenerationRegistry` sections to be current,
/// restores missing sections from verified content-addressed objects through
/// `Probe_Restore_With` and then returns the stored manifest without writing.
/// A miss runs `Machine::Emit`, publishes both derived kinds and records the
/// section rows. The check run always derives the fresh manifest; its
/// per-row/certificate verification is reused from the shared
/// `Validate::Incremental` pass-outcome ledger when the fresh base key, stored
/// manifest digest and authority/checker identity match a prior pass with no
/// findings, and a passing check records that outcome in the same ledger.
pub fn Fn(Root: &Path, Check: bool) -> Result<Outcome, String> {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest), Measured) =
		Hosted::Stage::Measure(|| Run_Inner(Root, Check));

	let Detail = match &Outcome {
		Ok(Result) => {
			let mut Detail = Hosted::Stage::Detail::New(Cache, Why)
				.With_Changed(if Check { false } else { Result.Changed });

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Cache,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		match Check {
			true => "Maintain.Provenance.Check",

			false => "Maintain.Provenance",
		},
		"Element/Maintain/Configuration/Source/Provenance/Run.rs",
		Measured,
		Detail,
	);

	if Outcome.is_ok() && !crate::Validate::Incremental::Bypass_Active() {
		Prune_Outcomes(Root);
	}

	Outcome
}

/// One bounded prune pass over the provenance verification namespaces
/// (`maintain-provenance-shard`, `maintain-provenance-check` and
/// `maintain-provenance-certificate`): active shard names, the single `check`
/// slot and the registry's certificate generator IDs are kept, while retired,
/// corrupt and excess rows are evicted in one collection pass with one
/// `Maintain.Verify.CachePrune` record and one `Last_Prune` snapshot. Other
/// verification namespaces are left to their owning callers. An active
/// Full/Release bypass scope is a no-op: any prior process snapshot is cleared
/// (pending invalidation counts stay intact) and no row is pruned.
pub fn Prune_Outcomes(Root: &Path) {
	if crate::Validate::Incremental::Bypass_Active() {
		crate::Validate::Incremental::Clear_Last_Prune();

		return;
	}

	let Shards = crate::Provenance::Shard::Active_Names();

	let Check_Name = String::from("check");

	let Certificate_Names: Vec<String> = crate::Registry::Ledger::Fn()
		.Generators
		.iter()
		.filter(|Each| !Each.Certificate.is_empty())
		.map(|Each| Each.ID.clone())
		.collect();

	let Certificate_Keep = match Certificate_Names.is_empty() {
		true => None,

		false => Some(Certificate_Names.as_slice()),
	};

	let Shard_Namespace =
		crate::Validate::Incremental::Namespace_For_Stage(super::Shard::Stage);

	let Check_Namespace = crate::Validate::Incremental::Namespace_For_Stage(
		"Maintain.Provenance.Check",
	);

	let Certificate_Namespace =
		crate::Validate::Incremental::Namespace_For_Stage(
			"Maintain.Provenance.Certificate",
		);

	let Extra = |Entry: &Hosted::Cache::Entry::Entry| {
		if Entry.Namespace.as_str() == Shard_Namespace.as_str() {
			return crate::Provenance::Shard::Removed(&Entry.Name, &Shards);
		}

		if Entry.Namespace.as_str() == Check_Namespace.as_str() {
			return Entry.Name != Check_Name;
		}

		if Entry.Namespace.as_str() == Certificate_Namespace.as_str() {
			return Certificate_Keep.is_some_and(|Names| {
				!Names.iter().any(|Each| Each == &Entry.Name)
			});
		}

		false
	};

	let Extra_Ref: &dyn Fn(&Hosted::Cache::Entry::Entry) -> bool = &Extra;

	let Excluded: Vec<&str> =
		crate::Validate::Incremental::Verification_Namespaces
			.iter()
			.copied()
			.filter(|Each| {
				!matches!(
					*Each,
					"maintain-provenance-shard"
						| "maintain-provenance-check"
						| "maintain-provenance-certificate"
				)
			})
			.collect();

	let _ = crate::Validate::Incremental::Prune_With_Dead_Except(
		Root,
		"",
		None,
		crate::Validate::Incremental::Maximum_Entries,
		Some(Extra_Ref),
		&Excluded,
	);
}

fn Run_Inner(Root: &Path, Check: bool) -> Run_Result {
	Hosted::Scan::Cache::Bind(Root);

	if Check {
		return Run_Check(Root);
	}

	Run_Write(Root)
}

fn Run_Check(Root: &Path) -> Run_Result {
	let Machine = Hosted::Derivation::Machine::New();

	let Input = super::Domain::Input { Root: Root.to_path_buf() };

	let mut Cached_Pass = false;

	let Result = (|| -> Result<Outcome, String> {
		let Derived = Machine
			.Derive::<super::Domain::Domain>(&Input)
			.map_err(|Why| Why.to_string())?;

		let Manifest = Derived.Value.clone();

		let Text = super::Manifest::JSON(&Manifest)?;

		// Read the check findings and the stored manifest through one verified
		// Store::Derived read transaction.
		let Snapshot =
			::Generator::Provenance::Digest::Section::Open_Derived_Snapshot::Fn(Root);

		let Stored = super::Manifest::Read_With(Root, Snapshot.as_ref()).ok();

		let Ledger = crate::Registry::Ledger::Fn();

		// Per-shard verification runs once through the shared outcome ledger;
		// unchanged shards replay a prior pass and only changed shards
		// recompute.
		let (Shard_Input, Shards) = match super::Shard::Verify(Root, true) {
			Ok(Shards) => (Some(Shards.clone()), Shards),

			Err(_) => (None, Vec::new()),
		};

		let Shard_Roots: Vec<(String, String)> = Shards
			.iter()
			.map(|Each| (Each.Shard.clone(), Each.Root.clone()))
			.collect();

		let Context_Digest = super::Check::Context_Digest_With(
			Root,
			&Ledger,
			Snapshot.as_ref(),
			&Shard_Roots,
		);

		// Semantic pass-outcome identity of the check: the shared Deriver's
		// base key (the fingerprint of the fresh canonical manifest text), the
		// stored manifest content digest, the ledger/source/certificate context
		// digest and the provenance authority/checker vocabulary. The same
		// identity proves the same manifest, the same recorded rows, the same
		// certificate state and the same checker logic, so a prior pass is
		// reused without re-running the per-row/certificate verification.
		let Stage = "Maintain.Provenance.Check";

		let Name = "check";

		let Stored_Digest = match &Stored {
			Some(Stored) => {
				super::Manifest::JSON(Stored)
					.map(|Stored_Text| {
						Hosted::Digest::Bytes::Fn(Stored_Text.as_bytes())
					})
					.unwrap_or_default()
			},

			None => String::from("missing"),
		};

		let Check_Input = Hosted::Stage::Digest_Parts(&[
			"land.provenance-check-input/1",
			Derived.Input.0.as_str(),
			Stored_Digest.as_str(),
			Context_Digest.as_str(),
		]);

		let Check_Owner = Hosted::Stage::Digest_Parts(&[
			"land.provenance-check-owner/1",
			Contract::Domain_ID,
			Contract::Domain_Version,
			Contract::Manifest_Schema,
		]);

		let Check_Generator = Hosted::Stage::Digest_Parts(&[
			"land.provenance-check-generator/1",
			Hosted::Certificate::Schema,
			Hosted::Derivation::MachineVersion,
			crate::Validate::Incremental::Schema,
		]);

		let Check_Configuration =
			crate::Validate::Incremental::Configuration_Digest(
				Stage,
				Name,
				&[("check", "provenance")],
			);

		let Check_Identity =
			crate::Validate::Incremental::Identity_From_Digests(
				&crate::Validate::Incremental::Namespace_Of(Stage),
				Stage,
				Name,
				&Check_Input,
				&Check_Owner,
				&Check_Generator,
				&Check_Configuration,
			);

		let Cached = match &Check_Identity {
			Ok(Identity) => {
				crate::Validate::Incremental::Probe(Root, Identity, Stage, Name)
					.Is_Hit()
			},

			Err(_) => false,
		};

		Cached_Pass = Cached;

		let mut Findings = if Cached {
			Vec::new()
		} else {
			let mut Findings = super::Check::Fn_From_With_Shards(
				Root,
				&Ledger,
				Snapshot.as_ref(),
				Shard_Input,
			)?
			.0;

			if let Some(Stored) = &Stored {
				if Stored != &Manifest
					&& !Findings.iter().any(|Each| {
						Each.Kind == super::Check::Kind::MissingManifest
					}) {
					Findings.push(Finding {
						ID: String::from("Manifest"),
						Kind: super::Check::Kind::ManifestStale,
						Path: Contract::Manifest_Relative.to_string(),
						Detail: String::from(
							"stored manifest rows differ from a fresh derivation",
						),
						Regen: Contract::Regen_Command.to_string(),
					});
				}
			}

			Findings.sort_by(|A, B| {
				(&A.ID, &A.Kind, &A.Path).cmp(&(&B.ID, &B.Kind, &B.Path))
			});

			Findings.dedup();

			if Findings.is_empty() {
				if let Ok(Identity) = &Check_Identity {
					let _ = crate::Validate::Incremental::Record(
						Root, Identity, Stage, Name,
					);
				}
			}

			Findings
		};

		Ok(Outcome {
			Root: Root.to_path_buf(),
			Manifest,
			Text,
			Changed: false,
			Findings,
			Key: Derived.Key.0.clone(),
			Input_Key: Derived.Input.0.clone(),
			Certificate: Derived.Certificate.clone(),
			Check: true,
			Shards,
		})
	})();

	match Result {
		Ok(Outcome) => {
			let Input = Outcome.Input_Key.clone();

			let Output = Outcome.Key.clone();

			(
				Ok(Outcome),
				match Cached_Pass {
					true => Hosted::Stage::Cache_Status::Hit,
					false => Hosted::Stage::Cache_Status::Miss,
				},
				Hosted::Stage::Why_Rebuilt::Current,
				Some(Input),
				Some(Output),
			)
		},

		Err(Why) => {
			(
				Err(Why),
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Unknown,
				None,
				None,
			)
		},
	}
}

fn Run_Write(Root: &Path) -> Run_Result {
	let Machine = Hosted::Derivation::Machine::New();

	let Input = super::Domain::Input { Root: Root.to_path_buf() };

	let Input_Key = match Machine.Key_Of::<super::Domain::Domain>(&Input) {
		Ok(Key) => Key,

		Err(Why) => {
			return (
				Err(Why.to_string()),
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Unknown,
				None,
				None,
			);
		},
	};

	let Input_Digest = Input_Key.0.clone();

	let Identity = Hosted::Stage::Cache::Identity::New(
		Stage_Namespace,
		Stage_Name,
		&Stage_Generator(),
	)
	.With_Input(&Input_Digest)
	.With_Configuration(
		&::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
			("stage", Stage_Namespace),
			("schema", Contract::Manifest_Schema),
			("domain", Contract::Domain_ID),
		]),
	);

	let Manager = Hosted::Stage::Cache::Manager_Of(Root);

	let Decision = Hosted::Stage::Cache::Probe_Restore_With(
		&Manager,
		Root,
		&Identity,
		|Outputs| {
			::Generator::Provenance::Digest::Declared::Outputs_Current::Fn(
				Root, Outputs,
			)
		},
		|Output, Bytes| {
			::Generator::Provenance::Digest::Section::Restore_Stage::Fn(
				Root, Output, Bytes,
			)
		},
	);

	if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Decision {
		if let Ok(Manifest) = super::Manifest::Read(Root) {
			if let Ok(Text) = super::Manifest::JSON(&Manifest) {
				let Key =
					Hosted::Derivation::Machine::Fold_Key(&Input_Key, &[]);

				let mut Certificate = Certificate {
					Schema: Hosted::Certificate::Schema.to_string(),

					Machine: Machine.Version().to_string(),

					Domain: Contract::Domain_ID.to_string(),

					Generator: String::new(),

					Version: Contract::Domain_Version.to_string(),

					Input: Input_Key.clone(),

					Key: Key.clone(),

					Dependencies: Vec::new(),

					Stages: Vec::new(),

					Inputs: Vec::new(),

					Outputs: Vec::new(),

					Findings: Vec::new(),

					Invariants: Vec::new(),

					Regen: String::new(),

					Policy: String::new(),

					Metadata: Default::default(),
				};

				<super::Domain::Domain as Hosted::Derivation::Domain>::Provenance(
					&Input, &Manifest, &mut Certificate,
				);

				let Outcome = Outcome {
					Root: Root.to_path_buf(),

					Manifest,

					Text,

					Changed: false,

					Findings: Vec::new(),

					Key: Key.0.clone(),

					Input_Key: Input_Key.0.clone(),

					Certificate,

					Check: false,

					Shards: Vec::new(),
				};

				return (
					Ok(Outcome),
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					Some(Input_Digest),
					Some(Marker.Output_Digest.clone()),
				);
			}
		}
	}

	let (Cache, Why) = match &Decision {
		Hosted::Stage::Cache::Probe::Hit(_) => {
			(
				Hosted::Stage::Cache_Status::Miss,
				Hosted::Stage::Why_Rebuilt::Output_Missing,
			)
		},

		Hosted::Stage::Cache::Probe::Miss { Cache, Why } => (*Cache, *Why),
	};

	let Emitted = match Machine.Emit::<super::Domain::Domain>(&Input) {
		Ok(Emitted) => Emitted,

		Err(Why) => {
			return (
				Err(Why.to_string()),
				Cache,
				Hosted::Stage::Why_Rebuilt::Unknown,
				Some(Input_Digest),
				None,
			);
		},
	};

	let Changed = match super::Manifest::Write(Root, &Emitted.Value) {
		Ok(Changed) => Changed,

		Err(Why) => {
			return (
				Err(Why),
				Cache,
				Hosted::Stage::Why_Rebuilt::Unknown,
				Some(Input_Digest),
				None,
			);
		},
	};

	// The generation registry projection is published alongside the
	// provenance manifest so a standalone `Maintain Provenance` refreshes
	// both derived kinds; the typed `Registry` tables stay the owner.
	if let Err(Why) = crate::Registry::Projection::Publish(Root) {
		return (
			Err(Why),
			Cache,
			Hosted::Stage::Why_Rebuilt::Unknown,
			Some(Input_Digest),
			None,
		);
	}

	// The regeneration write path bounds the collector scan cache: stale parsed
	// rows and directory manifests are evicted and the shared manager enforces
	// its age/count/byte limits.
	let _ = Hosted::Scan::Cache::Collect();

	let Text = match super::Manifest::JSON(&Emitted.Value) {
		Ok(Text) => Text,

		Err(Why) => {
			return (
				Err(Why),
				Cache,
				Hosted::Stage::Why_Rebuilt::Unknown,
				Some(Input_Digest),
				None,
			);
		},
	};

	let Outputs =
		::Generator::Provenance::Digest::Declared::Outputs::Fn(Root, Stage_Outputs);

	let Output_Digest = Hosted::Stage::Cache::Digest_Outputs(&Outputs);

	let Marker = Hosted::Stage::Cache::Marker::New(
		"Maintain.Provenance",
		&Identity,
		&Output_Digest,
		Outputs,
	);

	let _ = Hosted::Stage::Cache::Record_With(
		&Manager,
		Root,
		&Identity,
		&Marker,
		|Output| {
			::Generator::Provenance::Digest::Section::Read_Stage::Fn(Root, Output)
		},
	);

	let Outcome = Outcome {
		Root: Root.to_path_buf(),

		Manifest: Emitted.Value,

		Text,

		Changed,

		Findings: Vec::new(),

		Key: Emitted.Key.0.clone(),

		Input_Key: Emitted.Certificate.Input.0.clone(),

		Certificate: Emitted.Certificate,

		Check: false,

		Shards: Vec::new(),
	};

	(Ok(Outcome), Cache, Why, Some(Input_Digest), Some(Output_Digest))
}

/// Number of generator/artifact groups in one outcome.
pub fn Group_Count(Outcome: &Outcome) -> usize { Groups(&Outcome.Manifest) }

use ::Generator::Provenance::Contract;
