//! # Repository::Merge::Parent: the commit `Parent/HEAD` points at
//!
//! ## What this is
//!
//! The parent tip a merge brings into the current branch.
//!
//! ## Why it exists
//!
//! `Merge` reads the parent's answer after the fetch; the symbolic
//! `refs/remotes/Parent/HEAD` is the only fact it needs. Keeping the lookup
//! separate means the merge body names the tip, not the ref grammar.
//!
//! ## What it refuses
//!
//! - A parent that resolves to nothing: `None`, so the caller reports the
//!   repository instead of merging a phantom commit.
//!
//! Implementation detail: `Fn` is the only function here.

/// The commit `Parent/HEAD` points at.
pub fn Fn(Handle:&git2::Repository) -> Option<git2::Oid> {
	Handle
		.find_reference("refs/remotes/Parent/HEAD")
		.ok()
		.and_then(|Each| Each.resolve().ok())
		.and_then(|Each| Each.target())
}
