//! # Repository::Upkeep::Settings::License: one spelling for a repository's licence file
//!
//! ## Contract
//!
//! - `Fn(Root: &Path, Whole: bool, DryRun: bool) -> Type<()>`: rename every
//!   `license.txt` and `license.md` under each repository in scope to
//!   `LICENSE`, through the worker pool.
//! - `MUST NOT` overwrite an existing `LICENSE`; the directory is reported as
//!   refused and left alone (mechanism: `match` on `Destination.exists()`).
//! - `MUST NOT` rename inside a vendored repository, meaning one with a
//!   `Parent` remote (mechanism: early `return` in `Rename`).
//! - `MUST NOT` rename when `DryRun` is true (mechanism: `if DryRun` before
//!   `std::fs::rename`).
//! - Refuses a failed rename as `Enum::IO` (mechanism: `Result` via `map_err`).
//!
//! ## Limits
//!
//! - Does not rename other licence spellings (`LICENCE`, `COPYING`, and so on).
//! - Does not descend into `node_modules`, `.git`, `Target`, `target`, `dist`,
//!   `build`, `Documentation`, `debug`, or nested repositories.
//! - Does not fail on a repository handle that cannot be opened; it treats that
//!   repository as non-vendored.
//!
//! Implementation detail: `Canonical::Const`, `Rename::Fn`, `Prune::Fn` and
//! `Wanted::Fn` are used by `Fn` alone.
//!
//! Test harness: `Tests` holds the `Rename::Fn` cases and their temporary
//! repository fixture.

pub mod Canonical;

pub mod Prune;

pub mod Rename;

pub mod Wanted;

/// Rename every `license.txt` and `license.md` in the tree to `LICENSE`.
///
/// # Errors
///
/// Returns an error when the repository scope or worker pool cannot run, or
/// when a rename fails with an I/O error.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Read::Locate::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["license", "rename"]);

	let Blocks =
		Pool::Ordered::Fn::Fn(&Tree, |Target| Rename::Fn(Target, DryRun))?;

	let mut Moved = 0usize;

	let mut Refused = 0usize;

	for (Block, Warnings, Renamed, Kept) in Blocks {
		print!("{Block}");

		for Warning in Warnings {
			Hosted::BestEffort_Stderr!("{Warning}\n");
		}

		Moved += Renamed;

		Refused += Kept;
	}

	Report::Detail(
		Word::Done,
		&[
			&Moved.to_string(),
			crate::Runtime::Report::Phase::Fn(DryRun, "to rename", "renamed"),
			&Refused.to_string(),
			"kept (LICENSE present)",
		],
	);

	Ok(())
}

/// Proves `Rename` moves a licence file, plans without moving on `DryRun`,
/// and refuses to overwrite an existing `LICENSE`.
#[cfg(test)]
mod Tests {
	/// A repository with a nested `license.txt`, and the target `Rename` takes.
	fn Repository(Label:&str) -> (PathBuf, crate::Repository::Struct) {
		let Root = std::env::temp_dir().join(format!(
			"maintain_license_test_{}_{}",
			Label,
			std::process::id()
		));

		let _ = fs::remove_dir_all(&Root);

		fs::create_dir_all(Root.join("Nested")).expect("Nested");

		git2::Repository::init(&Root).expect("init");

		fs::write(Root.join("Nested").join("license.txt"), b"")
			.expect("license.txt");

		(
			Root.clone(),
			crate::Repository::Struct { Name:"Test".to_string(), Path:Root },
		)
	}

	/// Renames a nested `license.txt` to `LICENSE` and reports one moved file.
	#[test]
	fn Renames_The_File_And_Reports_It() {
		let (Root, Target) = Repository("rename");

		let (Block, Warnings, Moved, Refused) =
			Rename(&Target, false).expect("rename");

		assert_eq!(Moved, 1);

		assert_eq!(Refused, 0);

		assert!(Warnings.is_empty());

		assert!(Block.contains("renamed"));

		assert!(Root.join("Nested").join("LICENSE").is_file());

		assert!(!Root.join("Nested").join("license.txt").exists());

		let _ = fs::remove_dir_all(&Root);
	}

	/// Reports a planned rename without touching the file on `DryRun`.
	#[test]
	fn Dry_Run_Reports_Without_Moving() {
		let (Root, Target) = Repository("dry");

		let (Block, _, Moved, _) = Rename(&Target, true).expect("plan");

		assert_eq!(Moved, 1);

		assert!(Block.contains("would rename"));

		assert!(Root.join("Nested").join("license.txt").is_file());

		let _ = fs::remove_dir_all(&Root);
	}

	/// Refuses a directory that already holds `LICENSE` and reports one kept
	/// file.
	#[test]
	fn Keeps_A_Directory_That_Already_Has_A_Licence() {
		let (Root, Target) = Repository("kept");

		fs::write(Root.join("Nested").join("LICENSE"), b"").expect("LICENSE");

		let (Block, Warnings, Moved, Refused) =
			Rename(&Target, true).expect("plan");

		assert_eq!(Moved, 0);

		assert_eq!(Refused, 1);

		assert_eq!(Warnings.len(), 1);

		assert!(Block.is_empty());

		assert!(Root.join("Nested").join("license.txt").is_file());

		let _ = fs::remove_dir_all(&Root);
	}

	use std::{fs, path::PathBuf};

	use super::Rename::Fn as Rename;
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::{
	Pool,
	Report,
	Walk::Entry::Struct as Entry,
};
