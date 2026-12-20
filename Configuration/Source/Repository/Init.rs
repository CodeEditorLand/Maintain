//! # Repository::Init: clone and check out every declared submodule
//!
//! ## Contract
//!
//! - `Fn(LandRoot: &Path, DryRun: bool) -> Type<()>`: walk `LandRoot` up to
//!   depth 8 and initialise every declared submodule whose clone is absent,
//!   reporting per-submodule outcomes.
//! - `MUST NOT` call `update` on an already-initialised submodule (mechanism:
//!   the `Initialised` check increments `Already` and skips the update).
//! - `MUST NOT` clone when `DryRun` is true (mechanism: `match` on `DryRun`).
//! - `MUST NOT` stop on a clone failure; the failure is warned and the walk
//!   continues (mechanism: `match` on `Each.update` returning `Err`).
//! - Refuses a submodule-list read failure as `Enum::Git` (mechanism: `Result`
//!   via `map_err` and `?`).
//!
//! ## Limits
//!
//! - Does not clone a submodule declared in `.gitmodules` but absent from the
//!   index; it reports it as declared-only.
//! - Does not recurse past `Cap` (8) levels of nested submodules.
//! - Does not verify that the remote is reachable before attempting `update`.
//!
//! Implementation detail: `Walk`, `Cap` and `Counts` are used by `Fn` alone.

use std::path::Path;

use Evidential::Word;

use crate::Runtime::{
	Error::{Enum, Result::Type},
	Report,
};

/// How deep the walk follows nested submodules before it stops.
const Cap:usize = 8;

/// What one run did, in the order the report prints it.
struct Counts {

	/// Submodules cloned in this run.
	Cloned:usize,

	/// Submodules already initialised before this run.
	Already:usize,

	/// Submodules declared in `.gitmodules` but absent from the index.
	Declared:usize,

	/// Submodules whose clone attempt failed.
	Failed:usize,
}

/// Clone and check out every declared submodule below the root.
///
/// # Errors
///
/// Returns an error when the repository scope cannot be resolved or when a
/// repository's submodule list cannot be read.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {

	Report::Line(
		Word::Submodule,

		&[
			"init",

			"recursive",

			crate::Runtime::Report::Phase::Fn(DryRun, "dry-run", "apply"),
		],
	);

	let mut Tally = Counts { Already:0, Cloned:0, Declared:0, Failed:0 };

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
	let Handle =
		M!(Take_Ok_Or(git2::Repository::open(At), Found, _, return Ok(())));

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
		let mut Each =
			M!(Take_Ok_Or(Handle.find_submodule(&Name), Found, _, continue));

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
