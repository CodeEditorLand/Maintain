//! # Repository::Upkeep::Mirror::Rebase::Rewrite::Empty: The tree with no entries, for a commit that has no parent.

/// The tree with no entries, for a commit that has no parent.
pub(crate) fn Fn(Handle:&git2::Repository) -> Result<git2::Tree<'_>, String> {
	let Written = M!(Handle
		.treebuilder(None)
		.and_then(|Builder| Builder.write())
		|> Context("empty tree"))?;

	M!(Handle.find_tree(Written) |> Context("empty tree"))
}

use std::path::Path;

use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::Result::Type;
use crate::Runtime::Report;
