//! # Validate::Certificate: cached Drift-based certificate verification
//!
//! ## Contract
//!
//! - One Maintain-owned wrapper over
//!   `Hosted::Derivation::Drift::Certificate::Verify_Certificate_With::Fn` and
//!   `Hosted::Derivation::Drift::Declaration::Verify_With::Fn`: the
//!   semantic certificate verification identity (committed certificate content,
//!   fresh emitted certificate bytes, current input/output Merkle section roots
//!   through `Hosted::Certificate::Current_Section_Root`, and authority/policy
//!   vocabulary) is probed against the one shared verification ledger
//!   (`Validate::Incremental`, Stage `Maintain.Validate.Certificate`, slot =
//!   certificate path) before the structural, freshness, authority and
//!   canonical-emit verification runs.
//! - Pass-only recording: a prior pass on the exact same identity returns no
//!   finding; a miss runs the existing Drift verifier and records only a
//!   zero-finding result. A failed verification is never recorded, and any
//!   changed certificate byte, fresh certificate, row digest, path, policy or
//!   authority field changes the identity and misses.
//! - Shard-aware identity: the Maintain cache key additionally folds
//!   `Provenance::Shard::Certificate_Shard_Digest_For(Root, committed)`, the
//!   per-shard `Store::Shard` Merkle roots of the shards named by the
//!   certificate's `Target/Knowledge.redb#<Section>` input/output rows. A
//!   changed shard therefore recomputes every certificate referencing that
//!   shard even when the referenced section's own digest is unchanged, while a
//!   change in another shard leaves the certificate key and its verified pass
//!   reusable. The helper wraps the caller resolver's section identity with the
//!   per-shard roots without changing the Hosted Drift verifier or adding a
//!   Store dependency to Hosted.
//! - Full/release bypass: `Validate::Incremental::Bypass_Active()`,
//!   `LAND_CERTIFICATE_OUTCOME_RECHECK` or `LAND_GATE_OUTCOME_RECHECK`, and a
//!   disabled shared cache (`LAND_REACTOR_BUILD=0`) all skip probing and
//!   recording, so a full run executes the existing verifier body uncached.
//! - Cross-run reuse: binds the shared `Hosted::Scan` persistent cache for
//!   `Root`; parsed certificates and directory manifests persist there, and
//!   `Hosted::Certificate`/`Digest::Session` reuse the persistent
//!   stamp-validated file-digest owner, so unchanged rows need no byte read.
//! - Observability: every probe records one `Hit` or `Miss` (or `Recheck` when
//!   full/release/explicit recheck bypasses the cache) and every written pass
//!   marker records `Recorded` in the shared process-local
//!   `Performance::Metrics::Certificate` collector; `Outcomes_JSON(Root)`
//!   projects the shared ledger rows of this stage beside that collector row.
//!   The collector is counters only, never a second cache.
//! - `Active_Paths() -> Vec<String>`: manifest of active certificate slot paths
//!   for this stage: non-empty certificate paths from the generation ledger's
//!   generator and artifact rows plus derivation-catalog ledger entries, sorted
//!   and deduplicated. A removed declaration is omitted so its pass row becomes
//!   a dead verification row for the shared ledger GC. `Removed(Name, Active)`
//!   reports certificate slot names absent from a non-empty manifest so
//!   `Test::Cache` maintenance and `Build::Pipeline`'s single prune can evict
//!   retired certificate rows in the same pass.
//! - `MUST NOT` own a second cache, table or JSON artifact: the only writes are
//!   passing markers in `Hosted::Stage::Cache` through `Validate::Incremental`.
//!
//! ## Limits
//!
//! - The identity computation still resolves each recorded certificate row to
//!   its current stamp/digest; the persistent scan and file-digest caches make
//!   that a metadata check for unchanged files and directories, while a cache
//!   hit skips the structural, freshness-comparison, authority and canonical
//!   emit checks.
//! - A certificate that cannot be read or parsed, or a fresh certificate that
//!   cannot be emitted, has no cacheable identity and always runs the existing
//!   verifier to produce its exact problem rows.

use std::path::Path;

/// Semantic stage id of cached certificate verification outcomes.
pub const Stage: &str = "Maintain.Validate.Certificate";

/// Environment variable forcing a certificate verification recheck.
pub const Recheck_Environment: &str = "LAND_CERTIFICATE_OUTCOME_RECHECK";

/// Whether a full/release or explicit recheck bypasses certificate outcomes.
pub fn Force_Recheck() -> bool {
	crate::Validate::Incremental::Bypass_Active()
		|| !Hosted::Cache::Enabled::Fn()
		|| Hosted::Environment::Read::Boolean(Recheck_Environment, false)
		|| Hosted::Environment::Read::Boolean(
			"LAND_GATE_OUTCOME_RECHECK",
			false,
		)
}

struct Outcome_Cache<'a> {
	Root: &'a Path,

	Relative: &'a str,

	Shard_Digest: String,
}

impl<'a> Outcome_Cache<'a> {
	fn New(Root: &'a Path, Relative: &'a str) -> Self {
		let Shard_Digest = match Hosted::Certificate::Read(Root, Relative) {
			Ok(Cert) => {
				crate::Provenance::Shard::Certificate_Shard_Digest_For(
					Root, &Cert,
				)
			},

			Err(_) => String::new(),
		};

		Outcome_Cache { Root, Relative, Shard_Digest }
	}
}

fn Identity_Key(
	Relative: &str,

	Identity: &str,

	Shard_Digest: &str,
) -> Result<Hosted::Stage::Cache::Identity, String> {
	let Name = Relative;

	let Input = Hosted::Stage::Digest_Parts(&[
		"land.certificate-outcome-input/1",
		Identity,
		Shard_Digest,
	]);

	let Owner = Hosted::Stage::Digest_Parts(&[
		"land.certificate-outcome-owner/1",
		Hosted::Certificate::Schema,
		Hosted::Certificate::Digest_Algorithm,
		Hosted::Derivation::MachineVersion,
	]);

	let Generator = Hosted::Stage::Digest_Parts(&[
		"land.certificate-outcome-generator/1",
		Stage,
		Hosted::Certificate::Schema,
		Hosted::Certificate::Digest_Algorithm,
	]);

	let Configuration = crate::Validate::Incremental::Configuration_Digest(
		Stage,
		Name,
		&[("check", "certificate"), ("schema", Hosted::Certificate::Schema)],
	);

	crate::Validate::Incremental::Identity_From_Digests(
		&crate::Validate::Incremental::Namespace_Of(Stage),
		Stage,
		Name,
		Input.as_str(),
		&Owner,
		&Generator,
		&Configuration,
	)
}

impl Hosted::Derivation::Drift::Certificate::Certificate_Outcome_Cache::Trait
	for Outcome_Cache<'_>
{
	fn Probe(&self, Identity: &str) -> bool {
		if Force_Recheck() {
			crate::Performance::Metrics::Certificate::Record(
				self.Relative,
				crate::Performance::Metrics::Certificate::Event::Recheck,
			);

			return false;
		}

		let Ok(Key) = Identity_Key(self.Relative, Identity, &self.Shard_Digest)
		else {
			crate::Performance::Metrics::Certificate::Record(
				self.Relative,
				crate::Performance::Metrics::Certificate::Event::Miss,
			);

			return false;
		};

		let Hit = crate::Validate::Incremental::Probe(
			self.Root,
			&Key,
			Stage,
			self.Relative,
		)
		.Is_Hit();

		crate::Performance::Metrics::Certificate::Record(
			self.Relative,
			match Hit {
				true => crate::Performance::Metrics::Certificate::Event::Hit,

				false => crate::Performance::Metrics::Certificate::Event::Miss,
			},
		);

		Hit
	}

	fn Record(&self, Identity: &str) {
		if Force_Recheck() {
			return;
		}

		let Ok(Key) = Identity_Key(self.Relative, Identity, &self.Shard_Digest)
		else {
			return;
		};

		if crate::Validate::Incremental::Record(
			self.Root,
			&Key,
			Stage,
			self.Relative,
		) {
			crate::Performance::Metrics::Certificate::Record(
				self.Relative,
				crate::Performance::Metrics::Certificate::Event::Recorded,
			);
		}
	}
}

/// Shared certificate outcome ledger rows for this stage plus the process-local
/// certificate outcome cache collector row, for Gate/Validate report extras.
pub fn Outcomes_JSON(Root: &Path) -> serde_json::Value {
	let Outcomes: Vec<serde_json::Value> =
		crate::Validate::Incremental::Outcomes(Root)
			.into_iter()
			.filter(|Each| Each.Stage == Stage)
			.map(|Each| Each.To_JSON())
			.collect();

	serde_json::json!({
		"collector": crate::Performance::Metrics::Certificate::Snapshot(),
		"outcomes": Outcomes,
	})
}

/// Active manifest certificate slot paths for `Maintain.Validate.Certificate`
/// outcome rows: non-empty certificate paths from generation-ledger generator
/// and artifact rows plus derivation-catalog ledger entries, sorted and
/// deduplicated. A removed declaration is omitted so its pass row becomes a
/// dead verification row for the shared ledger GC.
pub fn Active_Paths() -> Vec<String> {
	let Ledger = crate::Registry::Ledger::Fn();

	let mut Paths: Vec<String> = Vec::new();

	for Row in &Ledger.Generators {
		if !Row.Certificate.is_empty() {
			Paths.push(Row.Certificate.clone());
		}
	}

	for Row in &Ledger.Artifacts {
		if !Row.Certificate.is_empty() {
			Paths.push(Row.Certificate.clone());
		}
	}

	for Entry in crate::Derivation::Catalog::All() {
		let Path = Entry.Ledger.Certificate;

		if !Path.is_empty() {
			Paths.push(Path.to_string());
		}
	}

	Paths.sort();

	Paths.dedup();

	Paths
}

/// Whether `Name` is a certificate slot path absent from the active manifest;
/// an empty manifest is treated as unknown and never reports a path removed.
pub fn Removed(Name: &str, Active: &[String]) -> bool {
	!Active.is_empty() && !Active.iter().any(|Each| Each == Name)
}

/// Cached `Hosted::Derivation::Drift::Certificate::Verify_Certificate_With::Fn` through the
/// shared verification ledger and persistent scan/digest caches.
pub fn Verify_Certificate_With<F>(
	Root: &Path,

	Relative: &str,

	Fresh: &Hosted::Derivation::Certificate,

	Generator: &Hosted::Provenance::Emit::Generator,

	Resolve: F,
) -> Vec<Hosted::Derivation::Drift::Finding::Struct>
where
	F: Fn(
			&Hosted::Certificate::DigestRow,

			&Path,
		) -> Option<Result<(String, u64), String>>
		+ Sync, {
	Hosted::Scan::Cache::Bind(Root);

	let Cache = Outcome_Cache::New(Root, Relative);

	Hosted::Derivation::Drift::Certificate::Verify_Certificate_Cached::Fn(
		Root, Relative, Fresh, Generator, Resolve, &Cache,
	)
}

/// Cached `Hosted::Derivation::Drift::Declaration::Verify_With::Fn` for the certificate check;
/// outputs, inputs, rows and derivation findings keep the existing verifier.
pub fn Verify_With<F>(
	Declaration: &Hosted::Derivation::Drift::Declaration::Struct,

	Resolve: F,
) -> Hosted::Derivation::Drift::Report::Struct
where
	F: Fn(
			&Hosted::Certificate::DigestRow,

			&Path,
		) -> Option<Result<(String, u64), String>>
		+ Sync, {
	Hosted::Scan::Cache::Bind(Declaration.Root.as_path());

	let Relative = Declaration.Certificate.as_deref().unwrap_or("");

	let Cache = Outcome_Cache::New(Declaration.Root.as_path(), Relative);

	Hosted::Derivation::Drift::Declaration::Verify_With_Cached::Fn(Declaration, Resolve, &Cache)
}

/// `Verify_Certificate_With` with the canonical tree resolver.
pub fn Verify_Certificate(
	Root: &Path,

	Relative: &str,

	Fresh: &Hosted::Derivation::Certificate,

	Generator: &Hosted::Provenance::Emit::Generator,
) -> Vec<Hosted::Derivation::Drift::Finding::Struct> {
	Verify_Certificate_With(Root, Relative, Fresh, Generator, |_, _| None)
}

/// `Verify_With` with the canonical tree resolver.
pub fn Verify(
	Declaration: &Hosted::Derivation::Drift::Declaration::Struct,
) -> Hosted::Derivation::Drift::Report::Struct {
	Verify_With(Declaration, |_, _| None)
}

#[cfg(test)]
mod Test {
	use super::*;

	struct Temp {
		Root: std::path::PathBuf,
	}

	impl Temp {
		fn Create(Label: &str) -> Self {
			static NEXT: std::sync::atomic::AtomicUsize =
				std::sync::atomic::AtomicUsize::new(0);

			let Root = std::env::temp_dir().join(format!(
				"land-certificate-outcome-{Label}-{}-{}",
				std::process::id(),
				NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
			));

			let _ = std::fs::remove_dir_all(&Root);

			std::fs::create_dir_all(&Root).expect("create temporary root");

			Temp { Root }
		}
	}

	impl Drop for Temp {
		fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.Root); }
	}

	fn Certificate(
		Root: &Path,

		Input: &str,
	) -> Hosted::Derivation::Certificate {
		let Row = Hosted::Certificate::DigestRow::From_File(Root, Input)
			.expect("input row");

		let Input_Key =
			Hosted::Derivation::Key::Of(&[b"certificate-test".as_slice()]);

		let Key = Hosted::Derivation::Machine::Fold_Key(&Input_Key, &[]);

		Hosted::Derivation::Certificate {
			Schema: Hosted::Certificate::Schema.to_string(),

			Machine: Hosted::Derivation::MachineVersion.to_string(),

			Domain: String::from("Maintain.Test"),

			Generator: String::from("Maintain Test"),

			Version: String::from("test/1"),

			Input: Input_Key,

			Key,

			Dependencies: Vec::new(),

			Stages: Vec::new(),

			Inputs: vec![Row],

			Outputs: Vec::new(),

			Findings: Vec::new(),

			Invariants: Vec::new(),

			Regen: String::from("Maintain Test"),

			Policy: String::from("CheckedIn"),

			Metadata: Default::default(),
		}
	}

	#[test]
	fn CertificateOutcomeIsReusedUntilInputOrCertificateChanges() {
		let Temp = Temp::Create("reuse");

		let Root = &Temp.Root;

		std::fs::write(Root.join("Input.txt"), "one\n").expect("write input");

		let Cert = Certificate(Root, "Input.txt");

		let Text =
			Hosted::Certificate::JSON(&Cert).expect("render certificate");

		std::fs::write(Root.join("Cert.json"), &Text)
			.expect("write certificate");

		let Generator = Hosted::Provenance::Emit::Generator::New(
			"Maintain Test",
			"test/1",
			"Maintain.Test",
			"Maintain Test",
		);

		let Resolve =
			|_: &Hosted::Certificate::DigestRow,

			 _: &Path|
			 -> Option<Result<(String, u64), String>> { None };

		let Check = || {
			Verify_Certificate_With(
				Root,
				"Cert.json",
				&Cert,
				&Generator,
				Resolve,
			)
		};

		assert!(Check().is_empty());

		let Identity =
			Hosted::Derivation::Drift::Certificate::Certificate_Verification_Identity::Fn(
				Root,
				"Cert.json",
				&Cert,
				&Generator,
				&Resolve,
			)
			.expect("identity");

		let Key =
			Identity_Key("Cert.json", &Identity, "").expect("identity key");

		assert!(
			crate::Validate::Incremental::Probe(Root, &Key, Stage, "Cert.json")
				.Is_Hit()
		);

		// The cached pass replays with no finding and no re-verification.
		assert!(Check().is_empty());

		// A changed input row changes the section root and misses the pass.
		std::fs::write(Root.join("Input.txt"), "changed\n")
			.expect("change input");

		let Changed = Check();

		assert!(Changed.iter().any(|Each| {
			Each.Kind == Hosted::Derivation::Drift::Finding::Kind::Enum::CertificateProblem
		}));

		// Restore the input: the original identity still hits its prior pass.
		std::fs::write(Root.join("Input.txt"), "one\n").expect("restore input");

		assert!(Check().is_empty());

		// A changed committed certificate drifts from the fresh certificate and
		// is never recorded as a pass.
		let Mutated = Text.replace("test/1", "test/2");

		std::fs::write(Root.join("Cert.json"), &Mutated)
			.expect("mutate certificate");

		let Drifted = Check();

		assert!(Drifted.iter().any(|Each| {
			Each.Kind == Hosted::Derivation::Drift::Finding::Kind::Enum::CertificateDrift
		}));
	}

	#[test]
	fn Active_Paths_Are_Sorted_Unique_And_Non_Empty() {
		let Paths = Active_Paths();

		assert!(!Paths.is_empty());

		assert!(Paths.iter().all(|Each| !Each.is_empty()));

		assert!(Paths.windows(2).all(|Each| Each[0] < Each[1]));

		assert!(!Removed("Removed/Certificate.json", &[]));

		assert!(!Removed(&Paths[0], &Paths));

		assert!(Removed("Removed/Certificate.json", &Paths));
	}
}
