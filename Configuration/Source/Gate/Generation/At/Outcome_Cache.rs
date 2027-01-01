//! # Gate::Generation::At::Outcome_Cache: per-file Gate check pass-outcome cache
//!
//! ## Contract
//!
//! - `Namespace` / `Stage`: the shared verification outcome ledger slot
//!   (`maintain-gate` / `Maintain.Gate`) used through
//!   `crate::Validate::Incremental::{Identity_From_Digests, Probe, Record}` and
//!   the existing `Hosted::Stage::Cache` manager; no second cache exists.
//! - `Slot(Check, Name)`: the canonical marker slot `<Check>/<Name>` so one
//!   per-file outcome never collides with the whole-check slot of the same
//!   name.
//! - `Identity(LandRoot, Check, Name, Content_Digest, Owner, Generator,
//!   Configuration)`: the semantic verification identity with input = content
//!   SHA-256, owner = check owner path, generator = check/generator identity
//!   and configuration = `Validate::Incremental::Configuration_Digest` over the
//!   check-specific semantic parameters (producer/version, pattern/allowlist
//!   schema, ...); no modification time, size or host path enters the key.
//! - `Probe` / `Record`: `Validate::Incremental::Probe` / `Record` for one
//!   per-file pass outcome; a hit requires the exact marker identity and
//!   canonical pass row, a failed outcome is never recorded.
//! - `Invalidate`: evicts the recorded pass marker for the identity through
//!   `Hosted::Stage::Cache::Manager::Evict` when a recheck fails, so a stale
//!   pass can never mask a failure.
//! - `Output_Digest`: canonical digest of the virtual pass outcome row for
//!   telemetry/tests.
//! - `Force_Recheck`: reads `LAND_GATE_OUTCOME_RECHECK` through
//!   `Hosted::Environment::Read::Boolean`; a true value bypasses the probe and
//!   reruns the check body. A `Validate::Incremental::Bypass_Scope`
//!   (full/release run) makes `Probe` report `Uncached`/`Cache_Disabled` and
//!   `Record` skip writes. `LAND_REACTOR_BUILD=0` disables the shared cache
//!   likewise.
//! - `MUST` treat the cache as advisory: a disabled cache, missing marker,
//!   corrupt payload, invalid identity or stale key misses and runs the body.
//!
//! ## Limits
//!
//! - The caller owns the check-specific content digest and configuration; this
//!   helper only builds the shared verification identity and pass row.

/// Shared verification outcome ledger namespace of per-file Gate outcomes.
pub const Namespace: &str = "maintain-gate";

/// Verification stage name used for the virtual pass outcome rows.
pub const Stage: &str = "Maintain.Gate";

/// Environment variable forcing per-file Gate outcome rechecks.
pub const Recheck_Environment: &str = "LAND_GATE_OUTCOME_RECHECK";

/// Whether an explicit full/release recheck was requested.
pub fn Force_Recheck() -> bool {
	Hosted::Environment::Read::Boolean(Recheck_Environment, false)
}

/// Canonical marker slot name of one per-file outcome of `Check`.
pub fn Slot(Check: &str, Name: &str) -> String { format!("{Check}/{Name}") }

/// Semantic verification identity of one per-file Gate outcome.
pub fn Identity(
	LandRoot: &std::path::Path,

	Check: &str,

	Name: &str,

	Content_Digest: &str,

	Owner: &str,

	Generator: &str,

	Configuration: &[(&str, &str)],
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Slot = Slot(Check, Name);

	let Config = crate::Validate::Incremental::Configuration_Digest(
		Stage,
		&Slot,
		Configuration,
	);

	crate::Validate::Incremental::Identity_From_Digests(
		Namespace,
		Stage,
		&Slot,
		Content_Digest,
		Owner,
		Generator,
		&Config,
	)
}

/// Probe one per-file Gate pass outcome; a forced recheck or a full/release
/// bypass scope reports an uncached miss without consulting the marker.
pub fn Probe(
	LandRoot: &std::path::Path,

	Check: &str,

	Name: &str,

	Content_Digest: &str,

	Owner: &str,

	Generator: &str,

	Configuration: &[(&str, &str)],
) -> Result<Hosted::Stage::Cache::Probe, String> {
	if Force_Recheck() {
		return Ok(Hosted::Stage::Cache::Probe::Miss {
			Cache: Hosted::Stage::Cache_Status::Uncached,

			Why: Hosted::Stage::Why_Rebuilt::Always_Run,
		});
	}

	if crate::Validate::Incremental::Bypass_Active() {
		return Ok(Hosted::Stage::Cache::Probe::Miss {
			Cache: Hosted::Stage::Cache_Status::Uncached,

			Why: Hosted::Stage::Why_Rebuilt::Cache_Disabled,
		});
	}

	let Slot = Slot(Check, Name);

	let Identity = Identity(
		LandRoot,
		Check,
		Name,
		Content_Digest,
		Owner,
		Generator,
		Configuration,
	)?;

	Ok(crate::Validate::Incremental::Probe(LandRoot, &Identity, Stage, &Slot))
}

/// Record a passing per-file Gate outcome.
pub fn Record(
	LandRoot: &std::path::Path,

	Check: &str,

	Name: &str,

	Content_Digest: &str,

	Owner: &str,

	Generator: &str,

	Configuration: &[(&str, &str)],
) -> bool {
	if crate::Validate::Incremental::Bypass_Active() {
		return false;
	}

	let Slot = Slot(Check, Name);

	let Ok(Identity) = Identity(
		LandRoot,
		Check,
		Name,
		Content_Digest,
		Owner,
		Generator,
		Configuration,
	) else {
		return false;
	};

	crate::Validate::Incremental::Record(LandRoot, &Identity, Stage, &Slot)
}

/// Evict a recorded per-file pass marker when a recheck fails.
pub fn Invalidate(
	LandRoot: &std::path::Path,

	Check: &str,

	Name: &str,

	Content_Digest: &str,

	Owner: &str,

	Generator: &str,

	Configuration: &[(&str, &str)],
) -> bool {
	let Ok(Identity) = Identity(
		LandRoot,
		Check,
		Name,
		Content_Digest,
		Owner,
		Generator,
		Configuration,
	) else {
		return false;
	};

	let Ok(Key) = Identity.Key() else {
		return false;
	};

	matches!(
		Hosted::Stage::Cache::Manager_Of(LandRoot).Evict(&Key),
		Hosted::Cache::Manager::Evict::Removed
			| Hosted::Cache::Manager::Evict::Absent
	)
}

/// Canonical digest of the virtual pass outcome row for telemetry/tests.
pub fn Output_Digest(Check: &str, Name: &str) -> Option<String> {
	let Slot = Slot(Check, Name);

	Some(Hosted::Stage::Cache::Digest_Outputs(&[
		crate::Validate::Incremental::Pass_Output(Stage, &Slot),
	]))
}
