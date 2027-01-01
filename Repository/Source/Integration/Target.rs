//! # Integration::Target: the commit one revision names
//!
//! ## Contract
//!
//! - `Fn(Handle, Rev) -> Option<git2::Oid>`: the commit one revision names.
//!
//! ## Limits
//!
//! - Returns `None` when the revision cannot be resolved or peeled to a commit.

/// The commit one revision names.
pub(in crate::Integration) fn Fn(
	Handle: &git2::Repository,

	Rev: &str,
) -> Option<git2::Oid> {
	let Object =
		M!(Take_Ok_Or(Handle.revparse_single(Rev), Each, _, return None));

	match Object.peel_to_commit() {
		Ok(Each) => Some(Each.id()),

		Err(_) => None,
	}
}
