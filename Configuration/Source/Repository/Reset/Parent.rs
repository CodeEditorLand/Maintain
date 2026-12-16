//! # Repository::Reset::Parent: the commit `Parent/HEAD` points at
//!
//! ## What this is
//!
//! The parent tip a reset moves the branch onto, read after the fetch.
//!
//! ## Why it exists
//!
//! The parent's own answer is `refs/remotes/Parent/HEAD`; a repository whose
//! fetch left no symbolic HEAD still resolves through `Parent/HEAD`. Reading
//! both in one chain means a reset never guesses a branch.
//!
//! ## What it refuses
//!
//! - A parent that resolves to nothing: `None`, so the caller reports the
//!   repository as unresolved instead of moving a branch to a phantom commit.
//!
//! Implementation detail: `Fn` is the only function here.

/// The commit `Parent/HEAD` points at, after a fetch.
pub fn Fn(Handle:&git2::Repository) -> Option<git2::Oid> {
	Handle
		.find_reference("refs/remotes/Parent/HEAD")
		.ok()
		.and_then(|Each| Each.resolve().ok())
		.and_then(|Each| Each.target())
		.or_else(|| {
			Handle
				.revparse_single("Parent/HEAD")
				.ok()
				.and_then(|Each| Each.peel_to_commit().ok())
				.map(|Each| Each.id())
		})
}
