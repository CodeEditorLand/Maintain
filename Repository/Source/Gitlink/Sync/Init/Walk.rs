//! # Repository::Gitlink::Sync::Init::Walk: initialise one repository's submodules

/// Initialise one repository's submodules, then descend into each of them.
pub fn Fn(
	At:&Path,

	Depth:usize,

	DryRun:bool,

	Tally:&mut super::Counts::InitCountsRow,
) -> ErrorResultType<()> {

	if Depth > super::Cap::Const || !At.is_dir() {
		return Ok(());
	}

	// A directory that is not a repository has nothing to declare, which is
	// the normal state of a submodule whose clone failed.
	let Handle =
		M!(Take_Ok_Or(git2::Repository::open(At), Found, _, return Ok(())));

	let Declared = Handle.submodules().map_err(|Cause| {
		RuntimeErrorEnum::Git(format!("submodules {}: {}", At.display(), Cause))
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

		super::Walk::Fn(&Where, Depth + 1, DryRun, Tally)?;
	}

	Ok(())
}

use std::path::Path;

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};

use ::Runtime::Report;
