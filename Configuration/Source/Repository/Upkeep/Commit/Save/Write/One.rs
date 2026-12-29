//! # Repository::Upkeep::Commit::Save::Write::One: Save one repository: one commit per directory, then push, then pull.

/// Save one repository: one commit per directory, then push, then pull.
pub(crate) fn Fn(Target:&crate::Repository::Struct, DryRun:bool) -> Type<()> {
	let Handle = crate::Repository::Read::Locate::Handle::Fn(Target)?;

	if Handle.index().map(|Index| Index.has_conflicts()).unwrap_or(false) {
		Report::Warn(
			&Target.Path.display().to_string(),
			Word::Skip,
			"unresolved conflict - left alone",
		);

		return Ok(());
	}

	let Staged = crate::Repository::Upkeep::Commit::Save::Write::Staged::Fn(
		&Handle, Target,
	)?;

	if Staged.is_empty() {
		Report::Detail(Word::Skip, &["nothing staged"]);

		return Ok(());
	}

	for (Group, (Directory, Files)) in
		crate::Repository::Upkeep::Commit::Save::Group::Groups::Fn(&Staged)
			.iter()
			.enumerate()
	{
		if DryRun {
			Report::Detail(
				Word::Plan,
				&[
					crate::Repository::Upkeep::Commit::Save::Group::Label::Fn(
						Directory,
					),
					&Files.len().to_string(),
				],
			);

			continue;
		}

		let Tree = crate::Repository::Upkeep::Commit::Save::Write::Sparse::Fn(
			&Handle, Files, Group,
		)?;

		let Oid = crate::Repository::Upkeep::Commit::Save::Record::Commit::Fn(
			&Handle,
			Tree,
			&crate::Repository::Upkeep::Commit::Save::Record::Message::Fn(
				Directory, Files,
			),
		)?;

		Report::Detail(
			Word::Commit,
			&[
				crate::Repository::Upkeep::Commit::Save::Group::Label::Fn(
					Directory,
				),
				&crate::Repository::Read::Walk::Short::Fn(Oid),
				&Files.len().to_string(),
			],
		);
	}

	if DryRun {
		return Ok(());
	}

	match crate::Repository::RemoteAccess::Access::Upstream::Fn(&Handle) {
		Some((Remote, Branch)) => {
			crate::Repository::Upkeep::Commit::Save::Remote::Push::Fn(
				&Handle, &Remote, &Branch,
			);

			crate::Repository::Upkeep::Commit::Save::Remote::Pull::Fn(
				&Handle, &Remote, &Branch,
			);
		},

		None => {
			Report::Detail(Word::Skip, &["no upstream - not pushed"]);
		},
	}

	Ok(())
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;
