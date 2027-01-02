//! # Regenerate::Checkpoint: semantic stage checkpoint/resume over the shared verification ledger
//!
//! ## Contract
//!
//! - One checkpoint slot per semantic stage key (the caller supplies the
//!   canonical key, e.g. `Build::Pipeline::Stage::Enum::ID()`): a passing stage
//!   outcome recorded through `Validate::Incremental` in the shared
//!   `Hosted::Stage::Cache` manager (`Namespace = "maintain-regenerate"`,
//!   `Stage_ID = "Maintain.Regenerate"`, `Name = <stage key>`). No second
//!   cache, store kind or JSON artifact.
//! - `Digests { Input, Owner, Generator, Configuration }`: the four semantic
//!   identity digests of one stage. `Identity(Key, &Digests)` is
//!   `Validate::Incremental::Identity_From_Digests` over those digests, so a
//!   change to any semantic input, owner, generator/version or configuration
//!   changes the cache key and makes the previous checkpoint stale.
//! - `Probe`/`Is_Current` hit only when the recorded marker repeats the exact
//!   identity and its single recorded outcome row equals
//!   `Validate::Incremental::Outcome_Digest(Stage_ID, Key)` (a prior pass). A
//!   failed stage never records; earlier completed stages stay recorded when a
//!   later stage fails, so a rerun resumes at the first incomplete or stale
//!   stage.
//! - `Record` writes the pass outcome only after the stage body succeeded.
//!   `Resume_Or_Run(Root, Key, Digests, Work)` skips `Work` on a current
//!   checkpoint and records it on success, returning whether it resumed.
//! - `Configuration_Digest(Key, Options)` folds the checkpoint schema, stage id
//!   and caller options through `Validate::Incremental::Configuration_Digest`
//!   (which folds the shared `LAND_*` environment), never a binary stamp.
//! - The caller (the stage DAG / `Regenerate::Run`) supplies the four semantic
//!   digests per stage from the stage owner's semantic inputs: the Rest fact
//!   stage input digest, the generator/derivation declarations and their
//!   declared input digests, the provenance Deriver input key, the Gate stage
//!   input digest, and the implementation/manual stage identities. It never
//!   reads an executable's size or modification time.
//! - `MUST NOT` key any checkpoint on executable size, modification time,
//!   package version or file metadata; only content/owner/generator/
//!   configuration digests.
//!
//! ## Limits
//!
//! - Advisory local state in the shared stage cache: a disabled cache
//!   (`LAND_REACTOR_BUILD` off), a corrupt or altered marker, a missing slot or
//!   an unavailable stage input digest is a miss and the stage body runs.
//! - A checkpoint hit skips the stage body; the stage owner's own output
//!   verification remains authoritative on the paths that read those outputs.
//! - Hashing declared inputs costs a walk of those inputs; the checkpoint
//!   trades that walk for skipping the stage body.

/// Semantic stage id of the regeneration checkpoint outcomes.
pub const Stage_ID: &str = "Maintain.Regenerate";

/// Namespace of Regenerate checkpoint slots in `Hosted::Stage::Cache`.
pub const Namespace: &str = "maintain-regenerate";

/// Checkpoint schema folded into every configuration digest.
pub const Schema: &str = "land.regenerate-checkpoint/1";

/// Explicit semantic identity digests of one checkpointed stage.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Digests {
	/// Digest of the stage's semantic inputs.
	pub Input: String,

	/// Digest of the stage owner's semantic identity (owner roots, generator
	/// and version).
	pub Owner: String,

	/// Semantic generator identity (readable stage/version id, never a binary
	/// stamp).
	pub Generator: String,

	/// Digest of the relevant configuration and environment.
	pub Configuration: String,
}

impl Digests {
	/// Build one digest set; every field must be non-empty for a cacheable
	/// checkpoint.
	pub fn New(
		Input: &str,

		Owner: &str,

		Generator: &str,

		Configuration: &str,
	) -> Self {
		Digests {
			Input: Input.to_string(),

			Owner: Owner.to_string(),

			Generator: Generator.to_string(),

			Configuration: Configuration.to_string(),
		}
	}

	/// Whether every semantic digest is present.
	pub fn Valid(&self) -> bool {
		!self.Input.is_empty()
			&& !self.Owner.is_empty()
			&& !self.Generator.is_empty()
			&& !self.Configuration.is_empty()
	}
}

/// Configuration digest for one checkpoint slot; folds the schema and options
/// through the shared verification configuration owner.
pub fn Configuration_Digest(Key: &str, Options: &[(&str, &str)]) -> String {
	let mut Pairs: Vec<(&str, &str)> = vec![("checkpoint", Schema)];

	Pairs.extend_from_slice(Options);

	crate::Validate::Incremental::Configuration_Digest(Stage_ID, Key, &Pairs)
}

/// Identity of one checkpoint slot in the shared verification ledger.
pub fn Identity(
	Key: &str,

	Digests: &Digests,
) -> Result<Hosted::Stage::Cache::Identity, String> {
	if Key.is_empty() || Key.contains('\0') {
		return Err(String::from("a checkpoint stage key is required"));
	}

	if !Digests.Valid() {
		return Err(format!("incomplete checkpoint digests for stage `{Key}`"));
	}

	crate::Validate::Incremental::Identity_From_Digests(
		Namespace,
		Stage_ID,
		Key,
		&Digests.Input,
		&Digests.Owner,
		&Digests.Generator,
		&Digests.Configuration,
	)
}

/// Probe the shared ledger for a completed pass of `Key` under `Digests`.
pub fn Probe(
	Root: &std::path::Path,

	Key: &str,

	Digests: &Digests,
) -> Hosted::Stage::Cache::Probe {
	match Identity(Key, Digests) {
		Ok(Identity) => {
			crate::Validate::Incremental::Probe(Root, &Identity, Stage_ID, Key)
		},

		Err(_) => {
			Hosted::Stage::Cache::Probe::Miss {
				Cache: Hosted::Stage::Cache_Status::Uncached,

				Why: Hosted::Stage::Why_Rebuilt::Uncacheable,
			}
		},
	}
}

/// Whether the stage completed with a passing outcome under `Digests`.
pub fn Is_Current(
	Root: &std::path::Path,

	Key: &str,

	Digests: &Digests,
) -> bool {
	Probe(Root, Key, Digests).Is_Hit()
}

/// Record a completed passing outcome for `Key` under `Digests`; a failed
/// stage never calls this.
pub fn Record(Root: &std::path::Path, Key: &str, Digests: &Digests) -> bool {
	match Identity(Key, Digests) {
		Ok(Identity) => {
			crate::Validate::Incremental::Record(Root, &Identity, Stage_ID, Key)
		},

		Err(_) => false,
	}
}

/// The virtual pass-outcome row selector for `Key`.
pub fn Outcome_At(Key: &str) -> String {
	crate::Validate::Incremental::Outcome_At(Stage_ID, Key)
}

/// The canonical pass-outcome digest for `Key`.
pub fn Outcome_Digest(Key: &str) -> String {
	crate::Validate::Incremental::Outcome_Digest(Stage_ID, Key)
}

/// Run `Work` only when the checkpoint is not current; record the passing
/// outcome after `Work` succeeds. Returns whether the stage was resumed.
pub fn Resume_Or_Run<E, F>(
	Root: &std::path::Path,

	Key: &str,

	Digests: &Digests,

	Work: F,
) -> Result<bool, E>
where
	F: FnOnce() -> Result<(), E>, {
	if Is_Current(Root, Key, Digests) {
		return Ok(true);
	}

	Work()?;

	let _ = Record(Root, Key, Digests);

	Ok(false)
}
