//! # Repository::Upkeep::Commit::Save::Write::Sparse: Build the tree one commit carries: HEAD, with only this group's entries.

/// Build the tree one commit carries: HEAD, with only this group's entries.
///
/// The index is copied, not borrowed: `read_tree` replaces the copy's contents
/// with HEAD's, the group's entries are replayed from the real index (mode and
/// object, stage 0), and a path the real index does not hold is removed. The
/// copy is removed before returning.
pub fn Fn(
	Handle:&git2::Repository,

	Files:&[String],

	Group:usize,
) -> ErrorResultType<git2::Oid> {

	let Head = crate::Upkeep::Commit::Save::Group::HeadTree::Fn(Handle).ok();

	let Real = Handle
		.index()
		.map_err(|Cause| RuntimeErrorEnum::Git(format!("index: {}", Cause)))?;

	let Source = Real
		.path()
		.ok_or_else(|| RuntimeErrorEnum::Git("the index has no path".to_string()))?;

	let Copy = env::temp_dir().join(format!(
		"maintain-save-{}-{}.index",

		std::process::id(),

		Group
	));

	fs::copy(Source, &Copy).map_err(RuntimeErrorEnum::IO)?;

	let Written = crate::Upkeep::Commit::Save::Write::TreeOf::Fn(
		&Copy,

		&Real,

		Head.as_ref(),

		Files,

		Handle,
	);

	let _ = fs::remove_file(&Copy);

	Written
}

use std::{
	env,
	fs,
};

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};
