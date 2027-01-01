//! # Repository::Upkeep::Settings::License::Rename: one repository's renames

/// One repository's renames, as the block it contributes to the report.
pub fn Fn(
	Target:&crate::RepositoryRepository,

	DryRun:bool,
) -> ErrorResultType<(String, Vec<String>, usize, usize)> {

	let mut Block = String::new();

	let mut Warnings:Vec<String> = Vec::new();

	let mut Moved = 0usize;

	let mut Refused = 0usize;

	// A repository with a `Parent` remote is a vendored fork: a rename here
	// would put our convention into somebody else's tree.
	let Vendored = match crate::Read::Locate::Handle::Fn(Target) {
		Ok(Handle) => Handle.find_remote("Parent").is_ok(),

		Err(_) => false,
	};

	if Vendored {
		return Ok((Block, Warnings, Moved, Refused));
	}

	let Here = Target.Path.clone();

	let Found = ::Runtime::Walk::Fn::Fn(
		&Here,

		|Entry:&Entry| !super::Prune::Fn(&Entry.Path, &Here),

		|Entry:&Entry| Entry.File && super::Wanted::Fn(&Entry.Path),
	);

	for At in &Found.Paths {
		let Directory = M!(Take_Some_Or(At.parent(), Found, continue));

		let Destination = Directory.join(super::Canonical::Const);

		if Destination.exists() {
			Refused += 1;

			Warnings.push(Evidential::Record::Refused::Fn(
				&At.display().to_string(),

				Word::Skip,

				&format!("{} already exists", super::Canonical::Const),
			));

			continue;
		}

		Moved += 1;

		Block.push_str(&Evidential::Record::Nested::Fn(
			Word::Moved,

			&[
				&At.display().to_string(),

				&Destination.display().to_string(),

				::Runtime::Report::Phase::Fn(DryRun, "would rename", "renamed"),
			],
		));

		Block.push('\n');

		if DryRun {
			continue;
		}

		std::fs::rename(At, &Destination).map_err(RuntimeErrorEnum::IO)?;
	}

	Ok((Block, Warnings, Moved, Refused))
}

use Evidential::Record::Word::Enum::RecordWord as Word;

use ::Generator::Runtime::Error::{RuntimeErrorEnum, Result::ErrorResultType};

use ::Runtime::Walk::Entry::WalkEntryRow as Entry;
