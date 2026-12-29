//! # Release::Note::Resolve: the commit one revision names

/// The commit one revision names.
pub(crate) fn Fn(Handle:&git2::Repository, Rev:&str) -> Type<git2::Oid> {
	let Object = Handle
		.revparse_single(Rev)
		.map_err(|Cause| Enum::Git(format!("{}: {}", Rev, Cause)))?;

	let Commit = Object
		.peel_to_commit()
		.map_err(|Cause| Enum::Git(format!("{}: {}", Rev, Cause)))?;

	Ok(Commit.id())
}

use ::Generator::Runtime::Error::{Enum, Result::Type};
