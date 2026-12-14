//! # Repository::License: one spelling for a repository's licence file
//!
//! ## What this is
//!
//! The `License` operation: every `license.txt` and `license.md` in the tree
//! renamed to `LICENSE`, in the directory it sits in.
//!
//! ## Why it exists
//!
//! Port of `Maintain/Move/license.sh`, which ran
//! `find . -iname license.txt -execdir mv {} LICENSE`. GitHub only detects a
//! licence file by a handful of spellings, and a vendored tree accumulates the
//! other ones - so one pass over the tree puts every repository on the spelling
//! that is recognised, and a tree that is already right is untouched.
//!
//! A repository operation is one open, one walk and a handful of renames, and
//! the repositories of this tree do not depend on each other, so the pass runs
//! through `Runtime::Pool` like every other repository verb: each repository
//! renders its own block, the blocks are printed in tree order, and the output
//! is the same as a sequential run while the work is spread over the machine.
//!
//! ## What it refuses
//!
//! - A build tree: `node_modules`, `.git`, `Target`, `target`, `dist` and
//!   `build` are pruned at descent, because a dependency's own licence file is
//!   not ours to rename.
//! - An overwrite: a directory that already holds a `LICENSE` is reported and
//!   left alone rather than losing one of the two files.
//! - A write on `--DryRun`: the renames are listed and nothing moves.
//!
//! The walk is `prun`'s: one worker pool for every pass in this crate, and a
//! refused directory is never opened rather than filtered after the fact.
//!
//! Implementation detail: `Rename`, `Prune` and `Wanted` are used by `Fn`
//! alone.

use std::path::Path;

use prun::Crawl::{self, Entry::Struct as Entry, Request::Struct as Request};

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Pool,
	Report::{self, Word},
};

/// The name GitHub recognises.
const Canonical:&str = "LICENSE";

/// Rename every `license.txt` and `license.md` in the tree to `LICENSE`.
pub fn Fn(Root:&Path, Whole:bool, DryRun:bool) -> Type<()> {
	let Tree = crate::Repository::Scope::Fn(Root, Whole)?;

	Report::Line(Word::Repository, &["license", "rename"]);

	let Blocks = Pool::Fn(&Tree, |Target| Rename(Target, DryRun))?;

	let mut Moved = 0usize;

	let mut Refused = 0usize;

	for (Block, Warnings, Renamed, Kept) in Blocks {
		print!("{Block}");

		for Warning in Warnings {
			eprintln!("{Warning}");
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

/// One repository's renames, as the block it contributes to the report.
fn Rename(
	Target:&crate::Repository::Struct,

	DryRun:bool,
) -> Type<(String, Vec<String>, usize, usize)> {
	let mut Block = String::new();

	let mut Warnings:Vec<String> = Vec::new();

	let mut Moved = 0usize;

	let mut Refused = 0usize;

	// A repository with a `Parent` remote is a vendored fork: `Current`
	// is a byte-exact mirror of upstream, so a rename here would put our
	// convention into somebody else's tree.
	let Vendored = match crate::Repository::Handle::Fn(Target) {
		Ok(Handle) => Handle.find_remote("Parent").is_ok(),

		Err(_) => false,
	};

	if Vendored {
		return Ok((Block, Warnings, Moved, Refused));
	}

	let Here = Target.Path.clone();

	let Found = Crawl::Fn(
		&Request::Fn(Here.clone()),
		|Entry:&Entry| !Prune(Entry.Path, &Here),
		|Entry:&Entry| Entry.File && Wanted(Entry.Path),
	);

	for At in &Found.Paths {
		let Directory = match At.parent() {
			Some(Found) => Found,

			None => continue,
		};

		let Destination = Directory.join(Canonical);

		if Destination.exists() {
			Refused += 1;

			Warnings.push(Report::Refused(
				&At.display().to_string(),
				Word::Skip,
				&format!("{} already exists", Canonical),
			));

			continue;
		}

		Moved += 1;

		Block.push_str(&Report::Nested(
			Word::Moved,
			&[
				&At.display().to_string(),
				&Destination.display().to_string(),
				crate::Runtime::Report::Phase::Fn(
					DryRun,
					"would rename",
					"renamed",
				),
			],
		));

		Block.push('\n');

		if DryRun {
			continue;
		}

		std::fs::rename(At, &Destination).map_err(Enum::IO)?;
	}

	Ok((Block, Warnings, Moved, Refused))
}

/// Whether a path carries one of the spellings this pass renames.
fn Wanted(At:&Path) -> bool {
	let Name = At
		.file_name()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_ascii_lowercase();

	matches!(Name.as_str(), "license.txt" | "license.md")
}

/// Whether a directory is one the walk never enters.
///
/// A nested repository is pruned too: `Repository::Tree` visits it as its own
/// target, so descending into it here would report the same file twice.
fn Prune(At:&Path, Root:&Path) -> bool {
	let Name = At.file_name().and_then(|Each| Each.to_str()).unwrap_or("");

	if matches!(
		Name,
		"node_modules"
			| ".git"
			| "Target"
			| "target"
			| "dist"
			| "build"
			| "Documentation"
			| "debug"
	) {
		return true;
	}

	At != Root && At.join(".git").exists()
}

#[cfg(test)]
mod Tests {

	use std::{fs, path::PathBuf};

	use super::Rename;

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
			crate::Repository::Struct { Path:Root, Name:"Test".to_string() },
		)
	}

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

	#[test]
	fn Dry_Run_Reports_Without_Moving() {
		let (Root, Target) = Repository("dry");

		let (Block, _, Moved, _) = Rename(&Target, true).expect("plan");

		assert_eq!(Moved, 1);

		assert!(Block.contains("would rename"));

		assert!(Root.join("Nested").join("license.txt").is_file());

		let _ = fs::remove_dir_all(&Root);
	}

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
}
