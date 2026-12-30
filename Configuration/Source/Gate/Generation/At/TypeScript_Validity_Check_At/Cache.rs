//! # Gate::Generation::At::TypeScript_Validity_Check_At::Cache: per-file tsrs outcome cache
//!
//! ## Contract
//!
//! - `Namespace` / `Stage`: the shared verification outcome ledger slot
//!   (`maintain-typescript-validity` / `TypeScriptValidity`) used through
//!   `crate::Validate::Incremental::{Identity_From_Digests, Probe, Record}` and the
//!   existing `Hosted::Stage::Cache` manager; no parallel cache exists.
//! - `Generator()`: the tsrs gate identity
//!   `tsrs@<Syntactic::TypeScript::Oxc::Core::version()>:TypeCheck::Gate:<Schema>`,
//!   so a tsrs compiler version or gate configuration change changes the key.
//! - `Arguments`: the exact virtual compiler argument set of
//!   `Syntactic::TypeScript::Validate::Gate` (`--noEmit --pretty false
//!   --skipLibCheck --target esnext --module esnext --moduleResolution bundler
//!   --jsx preserve --ignoreConfig`); `Schema` is bumped when the gate
//!   arguments or the cache key layout change.
//! - `Relative_Path(LandRoot, File)`: the root-relative forward-slashed slot
//!   name of one generated file; the identity slot is one marker per file.
//! - `Tsconfig_Digest(LandRoot, File)`: digest of the nearest `tsconfig.json`
//!   from the file's directory up to `LandRoot` (path plus content digest), or
//!   `tsconfig=none` when absent. The gate ignores tsconfig today; folding it
//!   into the configuration identity only adds safe invalidation.
//! - `Configuration_Digest(LandRoot, File)`: `crate::Validate::Incremental::
//!   Configuration_Digest(Stage, Name, ...)` over the tsrs version, the
//!   tsconfig digest, the gate arguments schema and the cache schema.
//! - `Identity(LandRoot, File, Content_Digest)`: the semantic verification
//!   identity with input = file content SHA-256, owner =
//!   `Syntactic::TypeScript::Validate::Gate`, generator = `Generator()` and
//!   configuration = `Configuration_Digest`; no modification time, file size
//!   or host path enters the key.
//! - `Probe` / `Record`: `crate::Validate::Incremental::Probe` and `Record` for one
//!   file pass outcome; a hit requires the exact marker identity and canonical
//!   pass row, a failed outcome is never recorded.
//! - `Invalidate(LandRoot, File, Content_Digest)`: evicts the recorded pass
//!   marker for the identity through `Hosted::Stage::Cache::Manager::Evict`
//!   when a recheck fails, so a stale pass can never mask a failure.
//! - `Output_Digest(LandRoot, File)`: canonical digest of the virtual pass
//!   outcome row for stage telemetry.
//! - `Force_Recheck()`: reads `LAND_TYPESCRIPT_VALIDITY_RECHECK` through
//!   `Hosted::Environment::Read::Boolean`; a true value (or an explicit
//!   `Check_Forced(..., true)`) bypasses the probe and rechecks every file.
//! - `MUST` treat the cache as advisory: a disabled cache, missing marker,
//!   corrupt payload, invalid identity or stale key misses and runs tsrs.
//!
//! ## Limits
//!
//! - The key covers the generated file content, the effective tsrs gate
//!   arguments/version and the nearest tsconfig; imported sibling files are
//!   resolved by the compiler from the real filesystem and are not part of
//!   the key, so a forced/full recheck is the way to revalidate after an
//!   external import change.
//! - The tsconfig digest is conservative because `TypeCheck::Gate` passes
//!   `--ignoreConfig`; a tsconfig edit invalidates the marker and reruns tsrs.

/// Shared verification outcome ledger namespace of the per-file cache.
pub const Namespace:&str = "maintain-typescript-validity";

/// Verification stage name used for the virtual pass outcome rows.
pub const Stage:&str = "TypeScriptValidity";

/// Semantic owner identity folded into the verification identity.
pub const Owner:&str = "Syntactic::TypeScript::Validate::Gate";

/// Schema tag of the per-file tsrs cache configuration.
pub const Schema:&str = "land.typescript-validity/1";

/// Exact virtual compiler argument set of `Syntactic::TypeScript::Validate::Gate`.
pub const Arguments:&str = "--noEmit --pretty false --skipLibCheck --target esnext --module esnext --moduleResolution bundler --jsx preserve --ignoreConfig";

/// Environment variable forcing a full per-file tsrs recheck.
pub const Recheck_Environment:&str = "LAND_TYPESCRIPT_VALIDITY_RECHECK";

/// Generator identity of the tsrs gate check.
pub fn Generator() -> String {
	format!(
		"tsrs@{}:TypeCheck::Gate:{}",
		Syntactic::TypeScript::Oxc::Core::version(),
		Schema
	)
}

/// Whether an explicit release/full recheck was requested.
pub fn Force_Recheck() -> bool {
	Hosted::Environment::Read::Boolean(Recheck_Environment, false)
}

/// Root-relative forward-slashed slot name of one generated file.
pub fn Relative_Path(LandRoot:&std::path::Path, File:&std::path::Path) -> String {
	let Relative = File.strip_prefix(LandRoot).unwrap_or(File);

	Hosted::Path::Slash::Fn(&Relative.to_string_lossy())
}

/// Digest of the nearest `tsconfig.json` from the file directory up to `LandRoot`.
pub fn Tsconfig_Digest(LandRoot:&std::path::Path, File:&std::path::Path) -> String {
	let mut Current = File.parent();

	while let Some(Dir) = Current {
		let Candidate = Dir.join("tsconfig.json");

		if Candidate.is_file() {
			if let Ok(Bytes) = std::fs::read(&Candidate) {
				let Relative = Candidate
					.strip_prefix(LandRoot)
					.map(|Each| Hosted::Path::Slash::Fn(&Each.to_string_lossy()))
					.unwrap_or_else(|_| {
						Hosted::Path::Slash::Fn(&Candidate.to_string_lossy())
					});

				let Digest = Hosted::Digest::Bytes::Fn(&Bytes);

				return Hosted::Stage::Digest_Parts(&[
					"tsconfig",
					Relative.as_str(),
					Digest.as_str(),
				]);
			}
		}

		if Dir == LandRoot {
			break;
		}

		Current = Dir.parent();
	}

	String::from("tsconfig=none")
}

/// Configuration digest of one generated file's tsrs check.
pub fn Configuration_Digest(LandRoot:&std::path::Path, File:&std::path::Path) -> String {
	let Name = Relative_Path(LandRoot, File);

	let Tsconfig = Tsconfig_Digest(LandRoot, File);

	let Version = Syntactic::TypeScript::Oxc::Core::version();

	let Pairs:[(&str, &str); 4] = [
		("tsrs", Version),
		("tsconfig", Tsconfig.as_str()),
		("arguments", Arguments),
		("schema", Schema),
	];

	crate::Validate::Incremental::Configuration_Digest(Stage, &Name, &Pairs)
}

/// Semantic verification identity of one generated file.
pub fn Identity(
	LandRoot:&std::path::Path,

	File:&std::path::Path,

	Content_Digest:&str,
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Name = Relative_Path(LandRoot, File);

	crate::Validate::Incremental::Identity_From_Digests(
		Namespace,

		Stage,

		&Name,

		Content_Digest,

		Owner,

		&Generator(),

		&Configuration_Digest(LandRoot, File),
	)
}

/// Probe the recorded pass outcome of one generated file; a forced recheck or
/// a full/release bypass scope reports an uncached miss.
pub fn Probe(
	LandRoot:&std::path::Path,

	File:&std::path::Path,

	Content_Digest:&str,
) -> Result<Hosted::Stage::Cache::Probe, String> {
	if Force_Recheck() {
		return Ok(Hosted::Stage::Cache::Probe::Miss {
			Cache:Hosted::Stage::Cache_Status::Uncached,

			Why:Hosted::Stage::Why_Rebuilt::Always_Run,
		});
	}

	if crate::Validate::Incremental::Bypass_Active() {
		return Ok(Hosted::Stage::Cache::Probe::Miss {
			Cache:Hosted::Stage::Cache_Status::Uncached,

			Why:Hosted::Stage::Why_Rebuilt::Cache_Disabled,
		});
	}

	let Name = Relative_Path(LandRoot, File);

	let Identity = Identity(LandRoot, File, Content_Digest)?;

	Ok(crate::Validate::Incremental::Probe(
		LandRoot, &Identity, Stage, &Name,
	))
}

/// Record a passing tsrs outcome of one generated file.
pub fn Record(
	LandRoot:&std::path::Path,

	File:&std::path::Path,

	Content_Digest:&str,
) -> bool {
	if crate::Validate::Incremental::Bypass_Active() {
		return false;
	}

	let Name = Relative_Path(LandRoot, File);

	let Ok(Identity) = Identity(LandRoot, File, Content_Digest) else {
		return false;
	};

	crate::Validate::Incremental::Record(LandRoot, &Identity, Stage, &Name)
}

/// Evict a recorded pass outcome when a recheck fails.
pub fn Invalidate(
	LandRoot:&std::path::Path,

	File:&std::path::Path,

	Content_Digest:&str,
) -> bool {
	let Ok(Identity) = Identity(LandRoot, File, Content_Digest) else {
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

/// Canonical digest of the virtual pass outcome row for stage telemetry.
pub fn Output_Digest(
	LandRoot:&std::path::Path,

	File:&std::path::Path,
) -> Option<String> {
	let Name = Relative_Path(LandRoot, File);

	Some(Hosted::Stage::Cache::Digest_Outputs(&[
		crate::Validate::Incremental::Pass_Output(Stage, &Name),
	]))
}
