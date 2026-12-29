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
//!   `Build::Package::Source::Derive`, materialize `app/` with
//!   `Build::Package::Copy::Fn`, build the manifest with
//!   `Build::Package::Emit::Build_Manifest`, write `BUILD.json` and
//!   `SHA256SUMS.txt` atomically with `Build::Package::Emit::Write_Manifest`,
//!   then verify the package with `Build::Package::Verify::Verify_Package`. A
//!   failed verification is a refusal naming every verification error.
//! - `Stage_Source(Source, Plan) -> Result<Outcome, String>`: the same copy ->
//!   emit -> verify sequence for an already derived `Package_Source` (the
//!   unit-test seam; `Stage_Package` calls it after derivation).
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

/// Derive, copy, emit and verify one portable package.
pub fn Stage_Package(
	Root:&Path,

	Plan:&crate::Build::Resolution::Plan::Struct,

	Environment:&HashMap<String, String>,

	Request:&Request,
) -> Result<Outcome, String> {
	let Source = Source::Derive(Root, Plan, Environment, Request)?;

	Stage_Source(&Source, Plan)
}

/// Copy, emit and verify an already derived package source.
pub fn Stage_Source(
	Source:&Package_Source,

	Plan:&crate::Build::Resolution::Plan::Struct,
) -> Result<Outcome, String> {
	Copy::Fn(Source)?;

	let Created_At = chrono::Local::now()
		.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, false);

	let Manifest = Emit::Build_Manifest(Source, Plan, &Created_At)?;

	let Emitted = Emit::Write_Manifest(&Manifest)?;

	let Verification = Verify::Verify_Package(Path::new(&Source.Package_Root));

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
}

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
};

use super::{
	Copy,
	Emit,
	Schema::{Package_Manifest, Package_Source, Verify_Report},
	Source,
	Verify,
};
