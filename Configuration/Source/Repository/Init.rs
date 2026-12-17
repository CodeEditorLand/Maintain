//! # Repository::Init: clone and check out every declared submodule
//!
//! ## What this is
//!
//! The `Init` operation: the recursive `git submodule update --init` a fresh
//! clone needs, walked from the Land root through every declared submodule
//! that is already present.
//!
//! ## Why it exists
//!
//! Every other repository verb reads `Repository::Tree`, and that walk only
//! follows *initialised* submodules - a declared-but-absent one is invisible
//! to it. The step that makes them visible therefore cannot live in that
//! walk; it is its own operation, and it is the first thing a checkout needs
//! before any of the others can answer.
//!
//! ## What it refuses
//!
//! - A silent failure: a submodule that cannot be cloned is reported with the
//!   reason and the walk continues, because one unreachable fork must not stop
//!   the other forty.
//! - A second depth rule: the descent stops at the same depth the tree walk
//!   stops at, so `Init` and `Status` see the same set of repositories.
//! - A write on `--DryRun`: the list of what would be cloned is printed and
//!   nothing is fetched.
//! - A hidden re-init: an already-initialised submodule is reported as such and
//!   never touched, so a run over a complete tree changes nothing.
//!
//! Implementation detail: `Walk`, `Cap` and `Counts` are used by `Fn` alone.

use std::path::Path;

use ::Report::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

/// How deep the walk follows nested submodules before it stops.
const Cap:usize = 8;

/// What one run did, in the order the report prints it.
struct Counts {
	Cloned:usize,

	Already:usize,

	Declared:usize,

	Failed:usize,
}

/// Clone and check out every declared submodule below the root.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	Report::Line(
		Word::Submodule,
		&[
			"init",
			"recursive",
			crate::Runtime::Report::Phase::Fn(DryRun, "dry-run", "apply"),
		],
	);

	let mut Tally = Counts { Cloned:0, Already:0, Declared:0, Failed:0 };

	Walk(LandRoot, 0, DryRun, &mut Tally)?;

	Report::Detail(
		Word::Done,
		&[
			&Tally.Cloned.to_string(),
			"cloned",
			&Tally.Already.to_string(),
			"already",
			&Tally.Declared.to_string(),
			"declared-only",
			&Tally.Failed.to_string(),
			"failed",
		],
	);

	Ok(())
}

/// Initialise one repository's submodules, then descend into each of them.
fn Walk(At:&Path, Depth:usize, DryRun:bool, Tally:&mut Counts) -> Type<()> {
	if Depth > Cap || !At.is_dir() {
		return Ok(());
	}

	// A directory that is not a repository has nothing to declare, which is
	// the normal state of a submodule whose clone failed.
	let Handle = match git2::Repository::open(At) {
		Ok(Found) => Found,

		Err(_) => return Ok(()),
	};

	let Declared = Handle.submodules().map_err(|Cause| {
		Enum::Git(format!("submodules {}: {}", At.display(), Cause))
	})?;

	// Names first: `update` needs an owned `Submodule`, and the iterator
	// hands out references.
	let Names:Vec<String> = Declared
		.iter()
		.filter_map(|Each| Each.name().ok().map(|Name| Name.to_string()))
		.collect();

	for Name in Names {
		let mut Each = match Handle.find_submodule(&Name) {
			Ok(Found) => Found,

			Err(_) => continue,
		};

		let Where = At.join(Each.path());

		// A name in `.gitmodules` with no gitlink in the index is not a
		// submodule the tree tracks, so there is nothing to clone: the file
		// and the index disagree, and that is the finding to report.
		if Each.index_id().is_none() {
			Tally.Declared += 1;

			Report::Warn(
				&Where.display().to_string(),
				Word::Submodule,
				"declared in .gitmodules but not in the index",
			);

			continue;
		}

		// `open` succeeds only for a submodule whose clone is present, which
		// is the state `--init` is supposed to produce.
		let Initialised = Each.open().is_ok();

		if Initialised {
			Tally.Already += 1;
		} else if DryRun {
			Tally.Cloned += 1;

			Report::Detail(Word::Submodule, &[&Name, "would clone"]);
		} else {
			// `git2` refuses to clone into a directory that already exists,
			// even an empty one left behind by an interrupted run - plain
			// `git submodule update --init` clears it, so do the same.
			let Empty = Where.is_dir()
				&& std::fs::read_dir(&Where)
					.map(|mut Entries| Entries.next().is_none())
					.unwrap_or(false);

			if Empty {
				let _ = std::fs::remove_dir(&Where);
			}

			match Each.update(true, None) {
				Ok(()) => {
					Tally.Cloned += 1;

					Report::Detail(Word::Submodule, &[&Name, "cloned"]);
				},

				Err(Cause) => {
					Tally.Failed += 1;

					Report::Warn(
						&Where.display().to_string(),
						Word::Submodule,
						&format!("clone: {}", Cause),
					);
				},
			}
		}

		Walk(&Where, Depth + 1, DryRun, Tally)?;
	}

	Ok(())
}
