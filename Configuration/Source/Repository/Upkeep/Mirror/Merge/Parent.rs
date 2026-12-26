//! # Repository::Upkeep::Mirror::Merge::Parent: the commit `Parent/HEAD` points at
//!
//! ## Contract
//!
//! - `Fn(Handle: &git2::Repository) -> Option<git2::Oid>`: resolve
//!   `refs/remotes/Parent/HEAD` to its target id.
//! - Returns `None` when the reference is absent, unresolvable, or symbolic
//!   without a direct target (mechanism: `Option` chain).
//!
//! ## Limits
//!
//! - Does not peel the target or verify that the object exists as a commit.

/// The target id of `refs/remotes/Parent/HEAD`.
pub fn Fn(Handle:&git2::Repository) -> Option<git2::Oid> {

	Handle
		.find_reference("refs/remotes/Parent/HEAD")
		.ok()
		.and_then(|Each| Each.resolve().ok())
		.and_then(|Each| Each.target())
}
