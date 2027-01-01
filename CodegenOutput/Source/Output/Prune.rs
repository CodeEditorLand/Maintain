//! # CodegenOutput::Output::Prune: remove stale files from a generated output directory
//!
//! ## Contract
//!
//! - `Fn(Directory:&Path, Keep:&[String], DryRun:bool, Label:&str) ->
//!   Type<bool>`: list every regular file below `Directory` through the shared
//!   `Hosted::Digest::Tree::Manifest`/`Parse_Manifest` owner and delete each
//!   file whose forward-slashed directory-relative path is not in `Keep`
//!   through the one generation-effect interpreter (`Emit::Apply::Fn` with
//!   `Effect::Enum::Delete`) on a real run; a dry run reports whether any stale
//!   file exists without deleting it. Returns whether any stale file was
//!   deleted or would be deleted. A missing directory is `Ok(false)`.
//! - `MUST` keep the current artifact set with the caller; this helper never
//!   renders, chooses files or creates directories.
//! - `MUST NOT` delete directories, symbolic links or files outside
//!   `Directory`: the manifest lists regular files only and each path is joined
//!   below `Directory`.
//! - Refuses an unreadable directory manifest or a failed delete as
//!   `Enum::Manifest` prefixed with `Label`.
//!
//! ## Limits
//!
//! - Callers own the complete keep set of the current run; a file the caller
//!   omits from `Keep` is deleted even when another generator wrote it, so the
//!   caller must own the whole output directory.
//!
//! Because: directory-output generators (DTO, EnvironmentRegistry,
//! ValueConverters) must delete files from removed families or owners instead
//! of leaving stale artifacts in a generated tree.

/// Delete stale files below one generated output directory.
///
/// # Errors
///
/// Returns `Enum::Manifest` prefixed with `Label` when the directory manifest
/// cannot be read or a stale file cannot be deleted.
pub fn Fn(
	Directory: &Path,

	Keep: &[String],

	DryRun: bool,

	Label: &str,
) -> ErrorResultType<bool> {
	if !Directory.is_dir() {
		return Ok(false);
	}

	let Manifest =
		Hosted::Digest::Tree::Manifest(Directory).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"{Label}: stale output scan: {Why}"
			))
		})?;

	let Rows =
		Hosted::Digest::Tree::Parse_Manifest(&Manifest).map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"{Label}: stale output manifest: {Why}"
			))
		})?;

	let mut Changed = false;

	for (Relative, _) in Rows {
		if Keep.iter().any(|Each| Each == &Relative) {
			continue;
		}

		let At = Directory.join(&Relative);

		let Effect =
			Effect::GenerationEffect::Delete { Path: At.display().to_string() };

		let Outcome = ::Generator::Codegen::Engine::Emit::Apply::Fn(
			&Effect, DryRun, None,
		)
		.map_err(|Why| {
			RuntimeErrorEnum::Manifest(format!(
				"{Label}: stale output `{Relative}`: {Why}"
			))
		})?;

		Changed |= Outcome.Changed;
	}

	Ok(Changed)
}

#[cfg(test)]
mod Test {
	use super::Fn;

	#[test]
	fn PruneRemovesOnlyStaleFilesAndDryRunKeepsThem() {
		let Root = TestSupport::Scratch::Dir::Fn("land-codegen-prune", "root");

		std::fs::create_dir_all(Root.join("nested")).expect("create");

		std::fs::write(Root.join("Keep.ts"), "keep").expect("write");

		std::fs::write(Root.join("Stale.ts"), "stale").expect("write");

		std::fs::write(Root.join("nested/Old.ts"), "old").expect("write");

		let Keep = vec![String::from("Keep.ts")];

		assert!(Fn(&Root, &Keep, true, "prune test").expect("dry prune"));

		assert!(Root.join("Stale.ts").is_file());

		assert!(Root.join("nested/Old.ts").is_file());

		assert!(Fn(&Root, &Keep, false, "prune test").expect("real prune"));

		assert!(Root.join("Keep.ts").is_file());

		assert!(!Root.join("Stale.ts").exists());

		assert!(!Root.join("nested/Old.ts").exists());

		assert!(!Fn(&Root, &Keep, false, "prune test").expect("second prune"));

		TestSupport::Scratch::Clean::Fn(&Root);
	}
}

use std::path::Path;

use Store::Build::Generation::Effect;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
