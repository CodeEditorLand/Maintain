//! # Repository::Upkeep::Commit::Save::Write::Sparse: Build the tree one commit carries: HEAD, with only this group's entries.

/// Build the tree one commit carries: HEAD, with only this group's entries.
///
/// The index is copied, not borrowed: `read_tree` replaces the copy's contents
/// with HEAD's, the group's entries are replayed from the real index (mode and
/// object, stage 0), and a path the real index does not hold is removed. The
/// copy is removed before returning.
pub(crate) fn Fn(
	Handle:&git2::Repository,

	Files:&[String],

	Group:usize,
) -> Type<git2::Oid> {
	let Head =
		crate::Repository::Upkeep::Commit::Save::Group::HeadTree::Fn(Handle)
			.ok();

	let Real = Handle
		.index()
		.map_err(|Cause| Enum::Git(format!("index: {}", Cause)))?;

	let Source = Real
		.path()
		.ok_or_else(|| Enum::Git("the index has no path".to_string()))?;

	let Copy = env::temp_dir().join(format!(
		"maintain-save-{}-{}.index",
		std::process::id(),
		Group
	));

	fs::copy(Source, &Copy).map_err(Enum::IO)?;

	let Written = crate::Repository::Upkeep::Commit::Save::Write::TreeOf::Fn(
		&Copy,
		&Real,
		Head.as_ref(),
		Files,
		Handle,
	);

	let _ = fs::remove_file(&Copy);

	Written
}

use std::{env, fs, path::Path};

use bbtree::unsync::BBTreeMap;
use Evidential::Record::Word::Enum::Enum as Word;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Report;
