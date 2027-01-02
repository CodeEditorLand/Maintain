//! # Build::Package::Stage: derive, copy, emit and verify one portable package
//!
//! ## Contract
//!
//! - `Request`: the caller's package request shared by the legacy build stage,
//!   the export `package` hook and `Maintain Build Package Stage`: `Requested`,
//!   optional `Package_Root`, optional `Built_Root` and optional `Exe_Path`.
//!   `Off()` / `Default` is the opt-out used when `--Package` is absent.
//! - `Stage_Package(Root, Plan, Environment, Request) -> Result<Outcome,
//!   String>`: derive the typed `Package_Source` with
//!   `Build::Package::Source::Derive`, materialize `app/` through the shared
//!   content-addressed stage cache (`Build::Package::Digest` owns the input,
//!   copy-plan and `app/` tree digests; `Build::Package::Copy` owns the
//!   incremental digest-keyed materialization and atomic directory swap), build
//!   the manifest with `Build::Package::Emit::Build_Manifest_With::Fn`, write
//!   `BUILD.json` and `SHA256SUMS.txt` through `Emit::Write_Manifest_With::Fn`
//!   (write-if-changed), then verify the package with
//!   `Build::Package::Verify::Verify_Package`. A failed verification is a
//!   refusal naming every verification error.
//! - `Stage_Source(Source, Plan) -> Result<Outcome, String>`: the same cached
//!   copy -> emit -> verify sequence for an already derived `Package_Source`
//!   (the unit-test seam; `Stage_Package` calls it after derivation). Only the
//!   `app/` materialization is skippable: an unchanged package source and a
//!   current recorded `app/` tree digest skip the copy, while manifest emit,
//!   write-if-changed and package verification always run and the real
//!   `Outcome` is returned. The app-tree rows captured by the cache probe are
//!   reused for the manifest's executable/node hashes and checksum rows, so an
//!   unchanged package is not re-hashed file by file before verification.
//! - Unchanged `BUILD.json` and `SHA256SUMS.txt` are reused byte-identically:
//!   the previous manifest's `Created_At` is kept when building it with the
//!   current source and app rows renders the exact existing bytes, and both
//!   files are written through `Hosted::File::Writes::WriteChangedBytes`. A captured
//!   `Build Package Verify --JSON` report therefore stays valid for `Build
//!   Package Probe` across repeated stages of the same package, so the packaged
//!   trace-capture and conformance lanes share one package without invalidating
//!   each other's verify report.
//! - Incremental restage: on an input-change miss `Copy::Materialize` builds a
//!   fresh staging tree from the copy plan, hardlinking every unchanged
//!   existing `app/` file (digest-keyed), copying only changed or new files,
//!   omitting deleted source files and creating every planned directory, then
//!   atomically swaps the staging directory into `app/` with the previous tree
//!   kept aside for restore on failure. `Copy_Decision` reports the per-file
//!   `Reused`, `Copied` and `Removed` counts (the package test seam).
//! - The copy stage uses `Hosted::Stage::Cache::Manager_Of(Land_Root)` only;
//!   its identity is `Maintain.Package.Copy@1` (`Generator`, the semantic copy
//!   stage version bumped only when copy semantics change, never on a
//!   package-version bump) over the content digest of every copy input and the
//!   configuration digest of the package shape (source, labels, resource map,
//!   output roots and plan staging). It emits one `Maintain.Package.Copy` stage
//!   record exposing Hit/Miss and `Why_Rebuilt` (`Cold`, `Input_Changed`,
//!   `Generator_Changed`, `Configuration_Changed`, `Output_Missing`,
//!   `Output_Changed`, `Cache_Disabled` or `Uncacheable`). A missing,
//!   non-directory or filesystem-root `Land_Root`, an unfingerprintable input
//!   or a disabled cache runs the incremental copy uncached and never writes
//!   outside the package's own Land root.
//! - The recorded `app/` root is a directory output whose digest is owned by
//!   `Build::Package::Digest::Output` (it keeps package directories such as
//!   `node_modules`, `dist`, `bin`, `obj` and `out` that
//!   `Hosted::Digest::Tree::Directory` prunes) and whose `At` is the package's
//!   absolute path. It therefore stays local-verified: the generic
//!   `Hosted::Stage::Cache` directory manifest cannot reproduce its digest, so
//!   no directory object is stored and a missing/changed `app/` tree runs the
//!   incremental copy locally instead of being restored from another worktree.
//! - `Outcome`: the written manifest, both file digests, the checksum row count
//!   and the typed `land.package-verify/1` verification report.
//! - The full package stage is persisted in `Hosted::Stage::Cache` too:
//!   `Stage_Generator` (`Maintain.Package.Stage@1`, namespace
//!   `maintain-package-stage`, slot `package-<packageRoot digest>`) keys the
//!   stage over the source facts, copy-input digest, plan projection and
//!   product document; its outputs are `BUILD.json`, `SHA256SUMS.txt` and the
//!   `app/` tree digest. A verified hit skips manifest emission, checksum
//!   collection and package verification's app-byte re-read: it reads the
//!   existing manifest/checksum bytes and replays the exact report through
//!   `Verify::Verify_Package_Known` using the copy probe's content-addressed
//!   app rows. The `Maintain.Package` stage record carries the full-stage cache
//!   status, why-rebuilt, input/output digests and changed flag; the
//!   `Maintain.Package.Copy` record carries the copy counts in `Copy_Decision`.
//! - `Stage_Package` runs one best-effort bounded
//!   `Build::Package::Cache::Prune` after a successful stage unless the shared
//!   cache is disabled or `Validate::Incremental::Bypass_Active()`
//!   (Full/Release/forced uncached runs), recorded as the uncached
//!   `Maintain.Package.CachePrune` maintenance stage, so package cache entries
//!   stay bounded and stale/corrupt markers are evicted without touching
//!   package outputs; `Stage_Source_With_Decisions` itself does not prune.
//! - `MUST` keep every schema, copy, hash and path rule in the sibling modules;
//!   this file only sequences them.
//!
//! ## Limits
//!
//! - Does not launch or smoke-test the package and does not sign an installer.
//! - A verification refusal happens after the manifest write so the operator
//!   can run `Build Package Verify` on the same package to inspect the errors.
//! - The hardlink reuse falls back to a full copy when the filesystem refuses a
//!   link; a full-stage cache hit still runs every verification report check
//!   over the manifest, checksum coverage, counts and known app digests.

/// Semantic generator identity of the package copy stage; bump when copy
/// semantics change (never on an unrelated package-version bump).
pub const Generator: &str = "Maintain.Package.Copy@1";

/// Semantic generator identity of the full package stage (manifest emit,
/// checksum coverage and verification).
pub const Stage_Generator: &str = "Maintain.Package.Stage@1";

/// The package request shared by the build paths and the package CLI.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Request {
	/// Whether packaging was requested (`--Package` or `Build Package Stage`).
	pub Requested: bool,

	/// The explicit package root; defaults to
	/// `<BuiltRoot>/<Host>/<Plan.Staging>`.
	pub Package_Root: Option<PathBuf>,

	/// The explicit built-packages root; defaults to `<LandRoot>/built`.
	pub Built_Root: Option<PathBuf>,

	/// An explicit executable override recorded as the Tauri executable
	/// source.
	pub Exe_Path: Option<PathBuf>,
}

impl Request {
	/// The opt-out request used when packaging was not requested.
	pub fn Off() -> Self { Self::default() }
}

/// The result of staging one portable package.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
	/// The written manifest.
	pub Manifest: Package_Manifest,

	/// Uppercase SHA-256 of the written `BUILD.json` bytes.
	pub Manifest_SHA256: String,

	/// Uppercase SHA-256 of the written `SHA256SUMS.txt` bytes.
	pub Sums_SHA256: String,

	/// Number of checksum rows written.
	pub Sums_Entries: usize,

	/// The verification report of the written package.
	pub Verification: Verify_Report,
}

/// Cache decision and per-file counts of the `app/` copy materialization; the
/// package tests read its fields, while production callers use the emitted
/// stage record.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Copy_Decision {
	/// Cache outcome of the copy stage (`Hit`, `Miss`, `Skip` or `Uncached`).
	pub(super) Cache: Hosted::Stage::Cache_Status,

	/// Why the copy ran or was skipped.
	pub(super) Why: Hosted::Stage::Why_Rebuilt,

	/// Unchanged files reused from the previous `app/` tree.
	pub(super) Reused: usize,

	/// Changed or new files copied from the package source.
	pub(super) Copied: usize,

	/// Previous `app/` files dropped because the source no longer has them.
	pub(super) Removed: usize,

	/// Semantic copy-input digest when the copy input was fingerprintable.
	pub(super) Input_Digest: Option<String>,
}

/// Cache decision and digests of the full package stage; the package tests
/// read its fields, while production callers use the emitted stage record.
#[allow(dead_code)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Stage_Decision {
	/// Cache outcome of the full package stage (`Hit`, `Miss`, `Skip` or
	/// `Uncached`).
	pub(super) Cache: Hosted::Stage::Cache_Status,

	/// Why the full package stage ran or was skipped.
	pub(super) Why: Hosted::Stage::Why_Rebuilt,

	/// Semantic input digest of the full package stage.
	pub(super) Input_Digest: Option<String>,

	/// Semantic output digest over `BUILD.json`, `SHA256SUMS.txt` and `app/`.
	pub(super) Output_Digest: Option<String>,

	/// Whether the stage emitted or rewrote package outputs.
	pub(super) Changed: bool,
}

/// Materialized package tree rows and content digest.
struct Materialized {
	Files: BBTreeMap<String, String>,

	App_Digest: String,
}

/// Derive, copy, emit and verify one portable package.
pub fn Stage_Package(
	Root: &Path,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,

	Environment: &BBTreeMap<String, String>,

	Request: &Request,
) -> Result<Outcome, String> {
	let ((Outcome, Decision), Measured) = Hosted::Stage::Measure(|| {
		let Source = match Source::Derive(Root, Plan, Environment, Request) {
			Ok(Source) => Source,

			Err(Why) => {
				return (
					Err(Why),
					Stage_Decision {
						Cache: Hosted::Stage::Cache_Status::Uncached,
						Why: Hosted::Stage::Why_Rebuilt::Unknown,
						Input_Digest: None,
						Output_Digest: None,
						Changed: false,
					},
				);
			},
		};

		let (Outcome, _Copy, Decision) =
			Stage_Source_With_Decisions(&Source, Plan);

		(Outcome, Decision)
	});

	let Detail = match (&Outcome, &Decision) {
		(Ok(Result), Decision) => {
			let Output_Digest =
				Decision.Output_Digest.clone().unwrap_or_else(|| {
					Hosted::Digest::Parts::Fn(&[
						Result.Manifest_SHA256.as_str(),
						Result.Sums_SHA256.as_str(),
					])
				});

			let mut Detail =
				Hosted::Stage::Detail::New(Decision.Cache, Decision.Why)
					.With_Output(Output_Digest)
					.With_Changed(Decision.Changed);

			if let Some(Digest) = &Decision.Input_Digest {
				Detail = Detail.With_Input(Digest.clone());
			}

			Detail
		},

		(Err(_), Decision) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Decision.Cache, Decision.Why)
					.With_Success(false);

			if let Some(Digest) = &Decision.Input_Digest {
				Detail = Detail.With_Input(Digest.clone());
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		"Maintain.Package",
		"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
		Measured,
		Detail,
	);

	if Outcome.is_ok() {
		Run_Automatic_Prune(Root);
	}

	Outcome
}

/// Whether `Stage_Package` may run its automatic bounded package-cache prune:
/// only when the shared cache is enabled and no full/release/forced bypass
/// scope is active, so uncached runs never mutate cache state.
pub(super) fn Automatic_Prune_Active() -> bool {
	Hosted::Cache::Enabled::Fn()
		&& !crate::Validate::Incremental::Bypass_Active()
}

/// Run the automatic bounded package-cache prune for one successful stage when
/// `Automatic_Prune_Active()` holds; best effort and never fails the stage.
pub(super) fn Run_Automatic_Prune(Root: &Path) {
	if !Automatic_Prune_Active() {
		return;
	}

	let _ = crate::Build::Package::Cache::Prune(
		Root,
		None,
		crate::Build::Package::Cache::Maximum_Entries,
	);
}

/// Copy, emit and verify an already derived package source.
pub fn Stage_Source(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,
) -> Result<Outcome, String> {
	Stage_Source_With_Decisions(Source, Plan).0
}

/// Copy, emit and verify one already derived package source and return the
/// copy cache decision alongside the outcome (the package test seam).
pub(super) fn Stage_Source_With_Decision(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,
) -> (Result<Outcome, String>, Copy_Decision) {
	let (Outcome, Copy, _Stage) = Stage_Source_With_Decisions(Source, Plan);

	(Outcome, Copy)
}

/// Copy, emit and verify one already derived package source and return both
/// the copy and full-stage cache decisions (the package test seam).
pub(super) fn Stage_Source_With_Decisions(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,
) -> (Result<Outcome, String>, Copy_Decision, Stage_Decision) {
	let ((Outcome, Copy, Stage), Measured) = Hosted::Stage::Measure(|| {
		Stage_Source_With_Decisions_Measured(Source, Plan)
	});

	crate::Performance::Metrics::Package::Record_Stage(
		Stage.Cache,
		Stage.Why,
		Stage.Changed,
		Measured.Wall_Millis,
	);

	(Outcome, Copy, Stage)
}

/// Measured body of `Stage_Source_With_Decisions`.
fn Stage_Source_With_Decisions_Measured(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,
) -> (Result<Outcome, String>, Copy_Decision, Stage_Decision) {
	let Package_Root = PathBuf::from(&Source.Package_Root);

	let Previous = Read_Previous_Manifest(&Package_Root);

	let (Materialized, Decision) = Materialize(Source, Plan);

	let Materialized = match Materialized {
		Ok(Materialized) => Materialized,

		Err(Why) => {
			let Stage = Stage_Decision {
				Cache: Decision.Cache,

				Why: Decision.Why,

				Input_Digest: None,

				Output_Digest: None,

				Changed: true,
			};

			return (Err(Why), Decision, Stage);
		},
	};

	let Files = Materialized.Files;

	let App_Digest = Materialized.App_Digest;

	let Stage_Input = Decision
		.Input_Digest
		.as_deref()
		.map(|Copy_Input| Stage_Input_Digest(Source, Plan, Copy_Input));

	let Manifest_Path = Package_Root.join(Manifest_File);

	let Sums_Path = Package_Root.join(Sums_File);

	let mut Stage_Cache = Decision.Cache;

	let mut Stage_Why = Decision.Why;

	let mut Stage_Identity: Option<Hosted::Stage::Cache::Identity> = None;

	let mut Stage_Manager: Option<Hosted::Cache::Manager::Manager> = None;

	let mut Stage_Root: Option<PathBuf> = None;

	if let Some(Input) = Stage_Input.as_deref() {
		if let Some(Root) = std::fs::canonicalize(&Source.Land_Root)
			.ok()
			.filter(|Each| Each.is_dir() && Each.file_name().is_some())
		{
			let Slot = format!(
				"package-{}",
				Hosted::Digest::Text::Fn(&Source.Package_Root)
			);

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-package-stage",
				&Slot,
				Stage_Generator,
			)
			.With_Input(Input)
			.With_Configuration(&Configuration(Source, Plan));

			let Manager = Hosted::Stage::Cache::Manager_Of(&Root);

			let App_Root_Text = Source.App_Root.clone();

			let Current_App_Digest = App_Digest.clone();

			let Probe = Hosted::Stage::Cache::Probe_Restore(
				&Manager,
				&Root,
				&Identity,
				|Outputs| {
					Package_Outputs_Current(
						Outputs,
						&Manifest_Path,
						&Sums_Path,
						&App_Root_Text,
						&Current_App_Digest,
					)
				},
			);

			Stage_Cache = Probe.Cache();

			Stage_Why = Probe.Why();

			if Probe.Is_Hit() {
				let Hit = (|| -> Result<Outcome, String> {
					let (Manifest_Digest, _) =
						Hosted::Digest::Stream::Read(&Manifest_Path)
							.map_err(|Why| format!("read BUILD.json: {Why}"))?;

					let Manifest =
						serde_json::from_reader::<_, Package_Manifest>(
							std::io::BufReader::new(
								std::fs::File::open(&Manifest_Path).map_err(
									|Why| format!("read BUILD.json: {Why}"),
								)?,
							),
						)
						.map_err(|Why| format!("BUILD.json parse: {Why}"))?;

					let Manifest_SHA256 = Manifest_Digest.to_ascii_uppercase();

					let Sums_SHA256 = Hosted::Digest::Stream::Read(&Sums_Path)
						.map_err(|Why| format!("read SHA256SUMS.txt: {Why}"))?
						.0
						.to_ascii_uppercase();

					let Verification = Verify::Verify_Package_Known(
						Path::new(&Source.Package_Root),
						&Files,
					);

					if !Verification.Verified {
						return Err(format!(
							"package verification failed for {}: {}",
							Source.Package_Root,
							Verification.Errors.join("; ")
						));
					}

					Ok(Outcome {
						Manifest,
						Manifest_SHA256,
						Sums_SHA256,
						Sums_Entries: Verification.Sums.Entries as usize,
						Verification,
					})
				})();

				if let Ok(Outcome) = Hit {
					let Output_Digest = Stage_Output_Digest(
						&Outcome.Manifest_SHA256,
						&Outcome.Sums_SHA256,
						&App_Digest,
					);

					return (
						Ok(Outcome),
						Decision.clone(),
						Stage_Decision {
							Cache: Hosted::Stage::Cache_Status::Hit,
							Why: Hosted::Stage::Why_Rebuilt::Current,
							Input_Digest: Stage_Input.clone(),
							Output_Digest: Some(Output_Digest),
							Changed: false,
						},
					);
				}

				Stage_Cache = Hosted::Stage::Cache_Status::Miss;

				Stage_Why = Hosted::Stage::Why_Rebuilt::Unknown;
			}

			Stage_Identity = Some(Identity);

			Stage_Manager = Some(Manager);

			Stage_Root = Some(Root);
		}
	}

	let Previous = Previous.or_else(|| Read_Previous_Manifest(&Package_Root));

	let Emitted = (|| -> Result<Outcome, String> {
		let Now = chrono::Local::now()
			.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, false);

		let Manifest = match &Previous {
			Some((Digest, Bytes, Manifest)) => {
				let Candidate = Emit::Build_Manifest_With::Fn(
					Source,
					Plan,
					&Manifest.Created_At,
					Some(&Files),
				)?;

				let Text = Emit::Render_Manifest::Fn(&Candidate)?;

				let Same = Text.len() as u64 == *Bytes
					&& Hosted::Digest::Bytes::Fn(Text.as_bytes()).as_str()
						== Digest.as_str();

				if Same {
					Candidate
				} else {
					Emit::Build_Manifest_With::Fn(Source, Plan, &Now, Some(&Files))?
				}
			},

			None => {
				Emit::Build_Manifest_With::Fn(Source, Plan, &Now, Some(&Files))?
			},
		};

		let Emitted = Emit::Write_Manifest_With::Fn(&Manifest, Some(&Files))?;

		let Verification =
			Verify::Verify_Package(Path::new(&Source.Package_Root));

		if !Verification.Verified {
			return Err(format!(
				"package verification failed for {}: {}",
				Source.Package_Root,
				Verification.Errors.join("; ")
			));
		}

		Ok(Outcome {
			Manifest: Emitted.Manifest,

			Manifest_SHA256: Emitted.Manifest_SHA256,

			Sums_SHA256: Emitted.Sums_SHA256,

			Sums_Entries: Emitted.Sums_Entries,

			Verification,
		})
	})();

	match Emitted {
		Ok(Outcome) => {
			let Output_Digest = Stage_Output_Digest(
				&Outcome.Manifest_SHA256,
				&Outcome.Sums_SHA256,
				&App_Digest,
			);

			if let (Some(Identity), Some(Manager), Some(Root)) =
				(&Stage_Identity, &Stage_Manager, &Stage_Root)
			{
				let Outputs = vec![
					Hosted::Stage::Cache::Output {
						At: Manifest_Path.display().to_string(),

						Digest: Outcome.Manifest_SHA256.to_ascii_lowercase(),
					},
					Hosted::Stage::Cache::Output {
						At: Sums_Path.display().to_string(),

						Digest: Outcome.Sums_SHA256.to_ascii_lowercase(),
					},
					Hosted::Stage::Cache::Output {
						At: Source.App_Root.clone(),

						Digest: App_Digest.clone(),
					},
				];

				let Marker_Output_Digest =
					Hosted::Stage::Cache::Digest_Outputs(&Outputs);

				let Marker = Hosted::Stage::Cache::Marker::New(
					"Maintain.Package.Stage",
					Identity,
					&Marker_Output_Digest,
					Outputs,
				);

				let _ = Hosted::Stage::Cache::Record(
					Manager, Root, Identity, &Marker,
				);
			}

			(
				Ok(Outcome),
				Decision,
				Stage_Decision {
					Cache: Stage_Cache,
					Why: Stage_Why,
					Input_Digest: Stage_Input,
					Output_Digest: Some(Output_Digest),
					Changed: true,
				},
			)
		},

		Err(Why) => {
			(
				Err(Why),
				Decision,
				Stage_Decision {
					Cache: Stage_Cache,
					Why: Stage_Why,
					Input_Digest: Stage_Input,
					Output_Digest: None,
					Changed: true,
				},
			)
		},
	}
}

/// Semantic input digest of the full package stage.
fn Stage_Input_Digest(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,

	Copy_Input: &str,
) -> String {
	let Source_Digest = Hosted::Digest::Text::Fn(&format!("{:?}", Source));

	let Plan_Projection =
		serde_json::to_string(&Plan_Metadata::From_Plan(Plan))
			.unwrap_or_default();

	let Plan_Digest = Hosted::Digest::Text::Fn(&Plan_Projection);

	let Product_Digest =
		match ::CodegenProduct::Product::Read::Fn(Path::new(&Source.Land_Root))
		{
			Ok(Document) => Hosted::Digest::Text::Fn(&Document.Text),

			Err(_) => String::from("absent"),
		};

	Hosted::Digest::Parts::Fn(&[
		"land.package-stage-input/1",
		&Source_Digest,
		Copy_Input,
		&Plan_Digest,
		&Product_Digest,
	])
}

/// Semantic output digest of the full package stage.
fn Stage_Output_Digest(
	Manifest_SHA256: &str,

	Sums_SHA256: &str,

	App_Digest: &str,
) -> String {
	Hosted::Digest::Parts::Fn(&[
		"land.package-stage-output/1",
		Manifest_SHA256,
		Sums_SHA256,
		App_Digest,
	])
}

/// Verify the recorded package stage outputs against the current files and
/// the copy stage's content-addressed app-tree digest.
fn Package_Outputs_Current(
	Outputs: &[Hosted::Stage::Cache::Output],

	Manifest_Path: &Path,

	Sums_Path: &Path,

	App_Root: &str,

	App_Digest: &str,
) -> Hosted::Stage::Cache::Output_State {
	if Outputs.is_empty() {
		return Hosted::Stage::Cache::Output_State::Missing;
	}

	if Outputs.len() != 3 {
		return Hosted::Stage::Cache::Output_State::Changed;
	}

	let Manifest_Text = Manifest_Path.display().to_string();

	let Sums_Text = Sums_Path.display().to_string();

	let mut State = Hosted::Stage::Cache::Output_State::Current;

	let mut Seen_Manifest = false;

	let mut Seen_Sums = false;

	let mut Seen_App = false;

	for Each in Outputs {
		if Each.At == App_Root {
			Seen_App = true;

			if Each.Digest != App_Digest {
				State = Hosted::Stage::Cache::Output_State::Changed;
			}

			continue;
		}

		let Path = if Each.At == Manifest_Text {
			Seen_Manifest = true;

			Manifest_Path
		} else if Each.At == Sums_Text {
			Seen_Sums = true;

			Sums_Path
		} else {
			return Hosted::Stage::Cache::Output_State::Changed;
		};

		match std::fs::symlink_metadata(Path) {
			Ok(Meta) if Meta.is_file() => {
				match Hosted::Digest::Stream::Read(Path) {
					Ok((Digest, _)) => {
						if Digest != Each.Digest {
							State = Hosted::Stage::Cache::Output_State::Changed;
						}
					},

					Err(_) => {
						return Hosted::Stage::Cache::Output_State::Missing;
					},
				}
			},

			Ok(_) => State = Hosted::Stage::Cache::Output_State::Changed,

			Err(_) => return Hosted::Stage::Cache::Output_State::Missing,
		}
	}

	if !Seen_Manifest || !Seen_Sums || !Seen_App {
		return Hosted::Stage::Cache::Output_State::Changed;
	}

	State
}

/// Read the previous manifest digest, byte length and parsed record when
/// present.
fn Read_Previous_Manifest(
	Package_Root: &Path,
) -> Option<(String, u64, Package_Manifest)> {
	let Manifest_Path = Package_Root.join(Manifest_File);

	let (Digest, Bytes) = Hosted::Digest::Stream::Read(&Manifest_Path).ok()?;

	let Handle = std::fs::File::open(&Manifest_Path).ok()?;

	let Manifest = serde_json::from_reader::<_, Package_Manifest>(
		std::io::BufReader::new(Handle),
	)
	.ok()?;

	Some((Digest, Bytes, Manifest))
}

/// Keep only file rows (dropping directory rows) as a relative-path map.
fn Files_From_Rows(Rows: &[(String, String)]) -> BBTreeMap<String, String> {
	Rows.iter()
		.filter(|(_, SHA)| SHA.as_str() != "directory")
		.map(|(Relative, SHA)| (Relative.clone(), SHA.clone()))
		.collect()
}

/// Materialize without a usable cache entry and capture the current rows.
fn Materialize_Uncached(
	Source: &Package_Source,
) -> (Result<Materialized, String>, Copy::Stats) {
	match Copy::Fn_With_Plan(Source) {
		Ok((Stats, Plan)) => {
			let (Rows, Tree) = Digest::Plan_Output_Rows(&Plan);

			(
				Ok(Materialized {
					Files: Files_From_Rows(&Rows),

					App_Digest: Tree,
				}),
				Stats,
			)
		},

		Err(Why) => (Err(Why), Copy::Stats::default()),
	}
}

/// Materialize the package `app/` tree through the shared stage cache.
///
/// A hit requires the full content-addressed key identity and a current
/// recorded `app/` tree digest; it skips the copy and returns the rows the
/// probe already hashed. A miss runs the incremental `Copy::Materialize` with
/// the probe's existing rows, records the fresh `app/` tree digest and returns
/// the new rows; a cache failure never fails the copy. An unusable `Land_Root`
/// or unfingerprintable input runs the incremental copy uncached so its own
/// error remains the reported cause.
fn Materialize(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,
) -> (Result<Materialized, String>, Copy_Decision) {
	let (
		(Outcome, Cache, Why, Input_Digest, Output_Digest, Changed, Stats),
		Measured,
	) = Hosted::Stage::Measure(|| {
		let Root = std::fs::canonicalize(&Source.Land_Root)
			.ok()
			.filter(|Each| Each.is_dir() && Each.file_name().is_some());

		let Some(Root) = Root else {
			let (Outcome, Stats) = Materialize_Uncached(Source);

			return (
				Outcome,
				Hosted::Stage::Cache_Status::Skip,
				Hosted::Stage::Why_Rebuilt::Uncacheable,
				None,
				None,
				true,
				Stats,
			);
		};

		if !Hosted::Cache::Enabled::Fn() {
			let (Outcome, Stats) = Materialize_Uncached(Source);

			return (
				Outcome,
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Cache_Disabled,
				None,
				None,
				true,
				Stats,
			);
		}

		let Copy_Plan = match Digest::Plan(Source) {
			Ok(Plan) => Plan,

			Err(_) => {
				let (Outcome, Stats) = Materialize_Uncached(Source);

				return (
					Outcome,
					Hosted::Stage::Cache_Status::Skip,
					Hosted::Stage::Why_Rebuilt::Uncacheable,
					None,
					None,
					true,
					Stats,
				);
			},
		};

		let Input_Digest = Copy_Plan.Input_Digest.clone();

		let Slot =
			format!("app-{}", Hosted::Digest::Text::Fn(&Source.Package_Root));

		let Identity = Hosted::Stage::Cache::Identity::New(
			"maintain-package-copy",
			&Slot,
			Generator,
		)
		.With_Input(&Input_Digest)
		.With_Configuration(&Configuration(Source, Plan));

		let Manager = Hosted::Stage::Cache::Manager_Of(&Root);

		let Captured: std::cell::RefCell<Option<Vec<(String, String)>>> =
			std::cell::RefCell::new(None);

		let Decision =
			Hosted::Stage::Cache::Probe(&Manager, &Identity, |Outputs| {
				Digest::Outputs_Current_Capture(Outputs, &Captured)
			});

		let (Existing, App_Digest) = match Captured.borrow().as_ref() {
			Some(Rows) => (Files_From_Rows(Rows), Digest::Rows_Digest(Rows)),

			None => {
				(
					Copy::Existing_Files(Path::new(&Source.App_Root)),
					Digest::Output(Path::new(&Source.App_Root))
						.unwrap_or_default(),
				)
			},
		};

		if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Decision {
			let Reused_Bytes: u64 = Existing
				.keys()
				.filter_map(|Relative| {
					std::fs::metadata(
						Path::new(&Source.App_Root).join(Relative),
					)
					.ok()
				})
				.map(|Meta| Meta.len())
				.sum();

			let Stats = Copy::Stats {
				Reused: Existing.len(),
				Copied: 0,
				Removed: 0,
				Reused_Bytes,
				Copied_Bytes: 0,
			};

			return (
				Ok(Materialized { Files: Existing, App_Digest }),
				Hosted::Stage::Cache_Status::Hit,
				Hosted::Stage::Why_Rebuilt::Current,
				Some(Input_Digest),
				Some(Marker.Output_Digest.clone()),
				false,
				Stats,
			);
		}

		let (Cache, Why) = (Decision.Cache(), Decision.Why());

		let Outcome = match Copy::Materialize(Source, &Copy_Plan, &Existing) {
			Ok(Stats) => {
				let (Rows, Tree) = Digest::Plan_Output_Rows(&Copy_Plan);

				let Outputs = vec![Hosted::Stage::Cache::Output {
					At: Source.App_Root.clone(),

					Digest: Tree.clone(),
				}];

				let Output_Digest =
					Hosted::Stage::Cache::Digest_Outputs(&Outputs);

				let Marker = Hosted::Stage::Cache::Marker::New(
					"Maintain.Package.Copy",
					&Identity,
					&Output_Digest,
					Outputs,
				);

				let _ = Hosted::Stage::Cache::Record(
					&Manager, &Root, &Identity, &Marker,
				);

				(
					Ok(Materialized {
						Files: Files_From_Rows(&Rows),

						App_Digest: Tree,
					}),
					Some(Output_Digest),
					Stats,
				)
			},

			Err(Why) => (Err(Why), None, Copy::Stats::default()),
		};

		let (Outcome, Output_Digest, Stats) = Outcome;

		(Outcome, Cache, Why, Some(Input_Digest), Output_Digest, true, Stats)
	});

	crate::Performance::Metrics::Package::Record_Copy(
		Cache,
		Why,
		Changed,
		Stats.Reused as u64,
		Stats.Copied as u64,
		Stats.Removed as u64,
		Stats.Reused_Bytes,
		Stats.Copied_Bytes,
		Measured.Wall_Millis,
	);

	let Detail = match &Outcome {
		Ok(_) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(Changed);

			if let Some(Digest) = &Input_Digest {
				Detail = Detail.With_Input(Digest.clone());
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Success(false);

			if let Some(Digest) = &Input_Digest {
				Detail = Detail.With_Input(Digest.clone());
			}

			Detail
		},
	};

	::Generator::Stage::Record(
		"Maintain.Package.Copy",
		"Element/Maintain/Configuration/Source/Build/Package/Stage.rs",
		Measured,
		Detail,
	);

	(
		Outcome,
		Copy_Decision {
			Cache,
			Why,
			Reused: Stats.Reused,
			Copied: Stats.Copied,
			Removed: Stats.Removed,
			Input_Digest,
		},
	)
}

/// Digest of the copy-relevant configuration: package source shape, labels,
/// resource destinations, output roots and the canonical plan staging shape.
fn Configuration(
	Source: &Package_Source,

	Plan: &crate::Build::Resolution::Plan::ResolutionPlanRow::Struct,
) -> String {
	let Map = match Source.Map.as_object() {
		Some(Entries) => {
			let mut Sorted: Vec<(&String, &serde_json::Value)> =
				Entries.iter().collect();

			Sorted.sort_by(|Left, Right| Left.0.cmp(Right.0));

			Sorted
				.iter()
				.map(|(Key, Value)| {
					format!(
						"{Key}\t{}",
						Value
							.as_str()
							.map(str::to_string)
							.unwrap_or_else(|| Value.to_string())
					)
				})
				.collect::<Vec<String>>()
				.join("\n")
		},

		None => Source.Map.to_string(),
	};

	let Executable =
		Source.Executable.as_ref().map(|Each| Each.Name.as_str()).unwrap_or("");

	::Generator::Provenance::Digest::Configuration::Configuration_Digest::Fn(&[
		("stage", "maintain-package-copy"),
		("source", Source.Source.as_str()),
		("buildKind", Source.Build_Kind.as_str()),
		("variant", Source.Variant.as_str()),
		("flavor", Source.Flavor.as_str()),
		("profile", Source.Profile.as_str()),
		("target", Source.Target.as_str()),
		("mapKind", Source.Map_Kind.as_str()),
		("map", Map.as_str()),
		("packageRoot", Source.Package_Root.as_str()),
		("appRoot", Source.App_Root.as_str()),
		("executable", Executable),
		("node", Source.Node.Name.as_str()),
		("staging", Plan.Staging.as_str()),
		("outDir", Plan.Out_Directory.as_str()),
		("shell", Plan.Shell.as_str()),
		("cargoProfile", Plan.Cargo_Profile.as_str()),
	])
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use super::{
	Copy,
	Digest,
	Emit,
	Schema::{
		Manifest_File,
		Package_Manifest,
		Package_Source,
		Plan_Metadata,
		Sums_File,
		Verify_Report,
	},
	Source,
	Verify,
};
