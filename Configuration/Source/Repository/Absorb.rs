//! # Repository::Absorb: move an embedded `.git` into `.git/modules`
//!
//! ## What this is
//!
//! `git submodule absorbgitdirs`, done here: every initialised submodule whose
//! `.git` is a real directory gets that directory moved into the parent's
//! module store, a `gitdir:` pointer left in its place, and its `core.worktree`
//! written so the moved store still knows where it is checked out.
//!
//! ## Why it exists
//!
//! A submodule checked out as a full repository carries a real `.git`
//! directory instead of the `.git` file that points into the parent's
//! `.git/modules` tree. The canonical layout is the pointer, and tooling that
//! walks the parent's module store misses a submodule that keeps its own.
//! Relocating the directory restores the layout in place.
//!
//! This used to be a `git` process because the doc claimed libgit2 has no such
//! call. It still has none - but the operation is not a libgit2 one: it is a
//! directory move, one line of pointer text, and one configuration key, all of
//! which are available without a process. So the seam call is retired rather
//! than documented, and the module now names the three steps instead of a
//! command line.
//!
//! ## What it refuses
//!
//! - A process: nothing here spawns `git`.
//! - A second store: a module directory that already exists is reported and
//!   left alone, because two stores for one submodule is a state to inspect and
//!   not one to guess at.
//! - A submodule that already points: a `.git` that is a file is the canonical
//!   layout and is counted as already absorbed.
//! - A write on a plan: `DryRun` counts and returns before anything moves.
//! - A lost pointer: the move happens first and the pointer is written second,
//!   so a failure to write leaves the store in place and reports, instead of
//!   deleting the only pointer to it.
//!
//! Schema index: `Absorb` declares the operation and its one relation.

use std::fs;

use crate::Runtime::Error::{Enum, Result::Type};

pub mod Relative {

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
}

/// Absorb the submodule git directories of `Target`.
pub fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<String> {
	let Declared = crate::Repository::Submodules::Fn(Target)?;

	let Handle = crate::Repository::Handle::Fn(Target)?;

	let mut Absorbed = 0usize;

	let mut Already = 0usize;

	let mut Refused = 0usize;

	for Each in Declared.iter().filter(|Each| Each.Initialised) {
		let Work = Target.Path.join(&Each.Path);

		let Embedded = Work.join(".git");

		if !Embedded.is_dir() {
			Already += 1;

			continue;
		}

		let Store = Handle.path().join("modules").join(&Each.Name);

		if Store.exists() {
			Refused += 1;

			continue;
		}

		Absorbed += 1;

		if DryRun {
			continue;
		}

		match Store.parent() {
			Some(Above) => {
				fs::create_dir_all(Above).map_err(Enum::IO)?;
			},

			None => {},
		}

		fs::rename(&Embedded, &Store).map_err(Enum::IO)?;

		// The pointer is relative, so a parent tree that is moved or cloned
		// keeps working; it is written after the move, because until the store
		// is in place there is nothing to point at.
		let Pointer = Relative::Fn(&Work, &Store);

		fs::write(&Embedded, format!("gitdir: {}\n", Pointer.display()))
			.map_err(Enum::IO)?;

		// A moved store no longer sits inside its own work tree, so the path
		// back has to be stated or every command run there reads the module
		// directory as bare.
		let mut Settings =
			git2::Config::open(&Store.join("config")).map_err(|Cause| {
				Enum::Git(format!("config {}: {}", Store.display(), Cause))
			})?;

		let Back = Relative::Fn(&Store, &Work);

		Settings
			.set_str("core.worktree", &Back.display().to_string())
			.map_err(|Cause| Enum::Git(format!("core.worktree: {}", Cause)))?;
	}

	Ok(match DryRun {
		true => {
			format!(
				"would absorb {} submodule git dir(s), {} already, {} refused",
				Absorbed, Already, Refused
			)
		},

		false => {
			format!(
				"absorbed {} submodule git dir(s), {} already, {} refused",
				Absorbed, Already, Refused
			)
		},
	})
}
