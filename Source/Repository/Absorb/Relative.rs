//! # Repository::Absorb::Relative: the path from one directory to another
//!
//! ## What this is
//!
//! The relative path that leads from one absolute directory to another,
//! both already canonical.
//!
//! ## Why it exists
//!
//! An absorbed submodule needs two pointers that survive a moved or cloned
//! parent: the `.git` file points at the store, and the store's
//! `core.worktree` points back. Both are relative, and both are this one
//! calculation.
//!
//! ## What it refuses
//!
//! - A second canonicalisation: the caller already holds canonical paths,
//!   so comparing components is enough.
//!
//! Implementation detail: `Fn` is the only function here.

use std::path::{Path, PathBuf};

/// The path from one directory to another, both absolute.
pub fn Fn(From:&Path, To:&Path) -> PathBuf {
	let Left:Vec<_> = From.components().collect();

	let Right:Vec<_> = To.components().collect();

	let Common = Left
		.iter()
		.zip(Right.iter())
		.take_while(|(One, Other)| One == Other)
		.count();

	let mut Out = PathBuf::new();

	for _ in Common..Left.len() {
		Out.push("..");
	}

	for Each in &Right[Common..] {
		Out.push(Each);
	}

	Out
}
