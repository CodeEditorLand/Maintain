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
//!   content-addressed stage cache (`Build::Package::Digest` owns the input and
//!   `app/` tree digests, `Build::Package::Copy::Fn` owns the atomic
//!   replacement), build the manifest with
//!   `Build::Package::Emit::Build_Manifest`, write `BUILD.json` and
//!   `SHA256SUMS.txt` atomically with `Build::Package::Emit::Write_Manifest`,
//!   then verify the package with `Build::Package::Verify::Verify_Package`. A
//!   failed verification is a refusal naming every verification error.
//! - `Stage_Source(Source, Plan) -> Result<Outcome, String>`: the same cached
//!   copy -> emit -> verify sequence for an already derived `Package_Source`
//!   (the unit-test seam; `Stage_Package` calls it after derivation). Only the
//!   `Copy::Fn` materialization is skippable: an unchanged package source and a
//!   current recorded `app/` tree digest skip the copy, while manifest emit,
//!   atomic write and package verification always run and the real `Outcome` is
//!   returned.
//! - The copy stage uses `Hosted::Stage::Cache::Manager_Of(Land_Root)` only;
//!   its identity is `Maintain.Package.Copy@<package version>` over the content
//!   digest of every copy input and the configuration digest of the package
//!   shape (source, labels, resource map, output roots and plan staging). It
//!   emits one `Maintain.Package.Copy` stage record exposing Hit/Miss and
//!   `Why_Rebuilt` (`Cold`, `Input_Changed`, `Generator_Changed`,
//!   `Configuration_Changed`, `Output_Missing`, `Output_Changed`,
//!   `Cache_Disabled` or `Uncacheable`). A missing, non-directory or
//!   filesystem-root `Land_Root`, an unfingerprintable input or a disabled
//!   cache runs `Copy::Fn` uncached and never writes outside the package's own
//!   Land root.
//! - The recorded `app/` root is a directory output whose digest is owned by
//!   `Build::Package::Digest::Output` (it keeps package directories such as
//!   `node_modules`, `dist`, `bin`, `obj` and `out` that
//!   `Hosted::Digest::Tree::Directory` prunes) and whose `At` is the package's
//!   absolute path. It therefore stays local-verified: the generic
//!   `Hosted::Stage::Cache` directory manifest cannot reproduce its digest, so
//!   no directory object is stored and a missing/changed `app/` tree runs
//!   `Copy::Fn` locally instead of being restored from another worktree.
//! - `Outcome`: the written manifest, both file digests, the checksum row count
//!   and the typed `land.package-verify/1` verification report.
//! - `MUST` keep every schema, copy, hash and path rule in the sibling modules;
//!   this file only sequences them.
//!
//! ## Limits
//!
//! - Does not launch or smoke-test the package and does not sign an installer.
//! - A verification refusal happens after the atomic manifest write so the
//!   operator can run `Build Package Verify` on the same package to inspect the
//!   errors.

/// The package request shared by the build paths and the package CLI.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Request {
	/// Whether packaging was requested (`--Package` or `Build Package Stage`).
	pub Requested:bool,

	/// The explicit package root; defaults to
	/// `<BuiltRoot>/<Host>/<Plan.Staging>`.
	pub Package_Root:Option<PathBuf>,

	/// The explicit built-packages root; defaults to `<LandRoot>/built`.
	pub Built_Root:Option<PathBuf>,

	/// An explicit executable override recorded as the Tauri executable
	/// source.
	pub Exe_Path:Option<PathBuf>,
}

impl Request {
	/// The opt-out request used when packaging was not requested.
	pub fn Off() -> Self { Self::default() }
}

/// The result of staging one portable package.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
	/// The written manifest.
	pub Manifest:Package_Manifest,

	/// Uppercase SHA-256 of the written `BUILD.json` bytes.
	pub Manifest_SHA256:String,

	/// Uppercase SHA-256 of the written `SHA256SUMS.txt` bytes.
	pub Sums_SHA256:String,

	/// Number of checksum rows written.
	pub Sums_Entries:usize,

	/// The verification report of the written package.
	pub Verification:Verify_Report,
}

/// Cache decision of the `app/` copy materialization; the package tests read
/// its fields, while production callers use the emitted stage record.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Copy_Decision {
	/// Cache outcome of the copy stage (`Hit`, `Miss`, `Skip` or `Uncached`).
	pub(super) Cache:Hosted::Stage::Cache_Status,

	/// Why the copy ran or was skipped.
	pub(super) Why:Hosted::Stage::Why_Rebuilt,
}

/// Derive, copy, emit and verify one portable package.
pub fn Stage_Package(
	Root:&Path,

	Plan:&crate::Build::Resolution::Plan::Struct,

	Environment:&HashMap<String, String>,

	Request:&Request,
) -> Result<Outcome, String> {
	let ((Outcome, Input_Digest), Measured) =
		Hosted::Stage::Measure(|| {
			let Source = match Source::Derive(Root, Plan, Environment, Request)
			{
				Ok(Source) => Source,

				Err(Why) => return (Err(Why), None),
			};

			let Input_Digest =
				Hosted::Stage::Digest_Text(&format!("{:?}", Source));

			let Outcome = Stage_Source(&Source, Plan);

			(Outcome, Some(Input_Digest))
		});

	let Detail = match &Outcome {
		Ok(Result) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Always_Run,
			)
			.With_Output(Hosted::Stage::Digest_Parts(&[
				Result.Manifest_SHA256.as_str(),
				Result.Sums_SHA256.as_str(),
			]))
			.With_Changed(true);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail = Hosted::Stage::Detail::New(
				Hosted::Stage::Cache_Status::Uncached,
				Hosted::Stage::Why_Rebuilt::Unknown,
			)
			.With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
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

	Outcome
}

/// Copy, emit and verify an already derived package source.
pub fn Stage_Source(
	Source:&Package_Source,

	Plan:&crate::Build::Resolution::Plan::Struct,
) -> Result<Outcome, String> {
	Stage_Source_With_Decision(Source, Plan).0
}

/// Copy, emit and verify one already derived package source and return the
/// copy cache decision alongside the outcome (the package test seam).
pub(super) fn Stage_Source_With_Decision(
	Source:&Package_Source,

	Plan:&crate::Build::Resolution::Plan::Struct,
) -> (Result<Outcome, String>, Copy_Decision) {
	let (Copied, Decision) = Materialize(Source, Plan);

	if let Err(Why) = Copied {
		return (Err(Why), Decision);
	}

	let Emitted = (|| -> Result<Outcome, String> {
		let Created_At = chrono::Local::now()
			.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, false);

		let Manifest = Emit::Build_Manifest(Source, Plan, &Created_At)?;

		let Emitted = Emit::Write_Manifest(&Manifest)?;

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
			Manifest:Emitted.Manifest,

			Manifest_SHA256:Emitted.Manifest_SHA256,

			Sums_SHA256:Emitted.Sums_SHA256,

			Sums_Entries:Emitted.Sums_Entries,

			Verification,
		})
	})();

	(Emitted, Decision)
}

/// Materialize the package `app/` tree through the shared stage cache.
///
/// A hit requires the full content-addressed key identity and a current
/// recorded `app/` tree digest; it skips `Copy::Fn` only. A miss runs
/// `Copy::Fn` and records the fresh `app/` tree digest; a cache failure never
/// fails the copy. An unusable `Land_Root` or unfingerprintable input runs
/// `Copy::Fn` uncached so its own error remains the reported cause.
fn Materialize(
	Source:&Package_Source,

	Plan:&crate::Build::Resolution::Plan::Struct,
) -> (Result<(), String>, Copy_Decision) {
	let ((Outcome, Cache, Why, Input_Digest, Output_Digest, Changed), Measured) =
		Hosted::Stage::Measure(|| {
			let Root = std::fs::canonicalize(&Source.Land_Root)
				.ok()
				.filter(|Each| Each.is_dir() && Each.file_name().is_some());

			let Some(Root) = Root else {
				let Outcome = Copy::Fn(Source);

				return (
					Outcome,
					Hosted::Stage::Cache_Status::Skip,
					Hosted::Stage::Why_Rebuilt::Uncacheable,
					None,
					None,
					true,
				);
			};

			if !Hosted::Cache::Enabled::Fn() {
				let Outcome = Copy::Fn(Source);

				return (
					Outcome,
					Hosted::Stage::Cache_Status::Uncached,
					Hosted::Stage::Why_Rebuilt::Cache_Disabled,
					None,
					None,
					true,
				);
			}

			let Input_Digest = match Digest::Input(Source) {
				Ok(Digest) => Digest,

				Err(_) => {
					let Outcome = Copy::Fn(Source);

					return (
						Outcome,
						Hosted::Stage::Cache_Status::Skip,
						Hosted::Stage::Why_Rebuilt::Uncacheable,
						None,
						None,
						true,
					);
				},
			};

			let Slot = format!(
				"app-{}",
				Hosted::Stage::Digest_Text(&Source.Package_Root)
			);

			let Identity = Hosted::Stage::Cache::Identity::New(
				"maintain-package-copy",
				&Slot,
				concat!("Maintain.Package.Copy@", env!("CARGO_PKG_VERSION")),
			)
			.With_Input(&Input_Digest)
			.With_Configuration(&Configuration(Source, Plan));

			let Manager = Hosted::Stage::Cache::Manager_Of(&Root);

			let Decision = Hosted::Stage::Cache::Probe(
				&Manager,
				&Identity,
				Digest::Outputs_Current,
			);

			if let Hosted::Stage::Cache::Probe::Hit(Marker) = &Decision {
				return (
					Ok(()),
					Hosted::Stage::Cache_Status::Hit,
					Hosted::Stage::Why_Rebuilt::Current,
					Some(Input_Digest),
					Some(Marker.Output_Digest.clone()),
					false,
				);
			}

			let (Cache, Why) = (Decision.Cache(), Decision.Why());

			let Outcome = Copy::Fn(Source);

			let mut Output_Digest = None;

			if Outcome.is_ok() {
				if let Ok(Tree) = Digest::Output(Path::new(&Source.App_Root)) {
					let Outputs = vec![Hosted::Stage::Cache::Output {
						At:Source.App_Root.clone(),

						Digest:Tree,
					}];

					let Digest =
						Hosted::Stage::Cache::Digest_Outputs(&Outputs);

					let Marker = Hosted::Stage::Cache::Marker::New(
						"Maintain.Package.Copy",
						&Identity,
						&Digest,
						Outputs,
					);

					let _ = Hosted::Stage::Cache::Record(
						&Manager, &Root, &Identity, &Marker,
					);

					Output_Digest = Some(Digest);
				}
			}

			(Outcome, Cache, Why, Some(Input_Digest), Output_Digest, true)
		});

	let Detail = match &Outcome {
		Ok(()) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Changed(Changed);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
			}

			if let Some(Digest) = Output_Digest {
				Detail = Detail.With_Output(Digest);
			}

			Detail
		},

		Err(_) => {
			let mut Detail =
				Hosted::Stage::Detail::New(Cache, Why).With_Success(false);

			if let Some(Digest) = Input_Digest {
				Detail = Detail.With_Input(Digest);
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

	(Outcome, Copy_Decision { Cache, Why })
}

/// Digest of the copy-relevant configuration: package source shape, labels,
/// resource destinations, output roots and the canonical plan staging shape.
fn Configuration(
	Source:&Package_Source,

	Plan:&crate::Build::Resolution::Plan::Struct,
) -> String {
	let Map = match Source.Map.as_object() {
		Some(Entries) => {
			let mut Sorted:Vec<(&String, &serde_json::Value)> =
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

	::Generator::Provenance::Digest::Configuration_Digest(&[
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

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};

use super::{
	Copy,
	Digest,
	Emit,
	Schema::{Package_Manifest, Package_Source, Verify_Report},
	Source,
	Verify,
};
