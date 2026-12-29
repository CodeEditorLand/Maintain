//! # Repository::Upkeep::Commit::Save::Record::Commit: The commit one group's tree becomes, and the move of the branch over it.

/// The commit one group's tree becomes, and the move of the branch over it.
pub(crate) fn Fn(
	Handle:&git2::Repository,

	Tree:git2::Oid,

	Message:&str,
) -> Type<git2::Oid> {
	let Object = Handle
		.find_tree(Tree)
		.map_err(|Cause| Enum::Git(format!("tree {}: {}", Tree, Cause)))?;

	let Signature = Handle
		.signature()
		.or_else(|_| git2::Signature::now("Maintain", "Maintain@Editor.Land"))
		.map_err(|Cause| Enum::Git(format!("signature: {}", Cause)))?;

	let (Parent, Name) = match Handle.head() {
		Ok(Current) => {
			(
				Current.peel_to_commit().ok(),
				Current
					.name()
					.map_err(|Cause| {
						Enum::Git(format!("head name: {}", Cause))
					})?
					.to_string(),
			)
		},

		// An unborn HEAD is a repository with no commits yet: the branch to
		// create is the one HEAD points at, and the commit has no parent.
		Err(_) => {
			let Symbolic = Handle
				.find_reference("HEAD")
				.map_err(|Cause| Enum::Git(format!("HEAD: {}", Cause)))?;

			(
				None,
				Symbolic
					.symbolic_target()
					.map_err(|Cause| Enum::Git(format!("HEAD: {}", Cause)))?
					.ok_or_else(|| {
						Enum::Git("HEAD is not symbolic".to_string())
					})?
					.to_string(),
			)
		},
	};

	let Parents:Vec<&git2::Commit> = Parent.iter().collect();

	let Oid = Handle
		.commit(None, &Signature, &Signature, Message, &Object, &Parents)
		.map_err(|Cause| Enum::Git(format!("commit: {}", Cause)))?;

	Handle
		.reference(&Name, Oid, true, "Save")
		.map_err(|Cause| Enum::Git(format!("move {}: {}", Name, Cause)))?;

	Ok(Oid)
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;
