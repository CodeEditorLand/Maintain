//! # Repository::Upkeep::Mirror::Rebase::Rewrite::Replay: Rebuild `Patch` on top of `Onto` commit by commit, then move it there.

/// Rebuild `Patch` on top of `Onto` commit by commit, then move it there.
pub(crate) fn Fn(
	Handle:&git2::Repository,

	Target:&crate::Repository::Struct,

	From:git2::Oid,

	Onto:git2::Oid,
) -> Result<(), String> {
	let Signature = M!(Handle
		.signature()
		.or_else(|_| git2::Signature::now("Maintain", "Maintain@Editor.Land"))
		|> Context("signature"))?;

	let mut Base = Onto;

	for Each in crate::Repository::Upkeep::Mirror::Rebase::Rewrite::Walk::Fn(
		Handle, From, Onto,
	)? {
		let Commit = Handle
			.find_commit(Each)
			.map_err(|Cause| format!("commit {}: {}", Each, Cause))?;

		// A root commit has no parent to be the merge base, so the empty tree
		// stands in for it and every path reads as an addition.
		let Ancestor = match Commit.parent(0) {
			Ok(Parent) => {
				Parent.tree().map_err(|Cause| {
					format!("tree {}: {}", Parent.id(), Cause)
				})?
			},

			Err(_) => {
				crate::Repository::Upkeep::Mirror::Rebase::Rewrite::Empty::Fn(
					Handle,
				)?
			},
		};

		let Parent = Handle
			.find_commit(Base)
			.map_err(|Cause| format!("commit {}: {}", Base, Cause))?;

		let Ours = Parent
			.tree()
			.map_err(|Cause| format!("tree {}: {}", Parent.id(), Cause))?;

		let Theirs = Commit
			.tree()
			.map_err(|Cause| format!("tree {}: {}", Commit.id(), Cause))?;

		let mut Index = Handle
			.merge_trees(&Ancestor, &Ours, &Theirs, None)
			.map_err(|Cause| format!("merge {}: {}", Commit.id(), Cause))?;

		if Index.has_conflicts() {
			return Err(format!(
				"{} conflicted path(s) replaying {}",
				crate::Repository::Upkeep::Mirror::Rebase::Check::Conflicts::Fn(
					&Index
				),
				&crate::Repository::Read::Walk::Short::Fn(Commit.id())
			));
		}

		let Written = M!(Index
			.write_tree_to(Handle)
			|> Context("write-tree"))?;

		let Object = Handle
			.find_tree(Written)
			.map_err(|Cause| format!("tree {}: {}", Written, Cause))?;

		Base = M!(Handle
			.commit(
				None,

				&Commit.author(),

				&Signature,

				M!(Commit.message() |> Default),

				&Object,

				&[&Parent],
			)
			|> Context("commit"))?;
	}

	crate::Repository::Upkeep::Mirror::Rebase::Rewrite::Move::Fn(
		Handle, Target, Base,
	)
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;
