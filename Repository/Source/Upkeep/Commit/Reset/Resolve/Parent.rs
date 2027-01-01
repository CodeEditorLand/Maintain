//! # Repository::Upkeep::Commit::Reset::Resolve::Parent: the commit `Parent/HEAD` points at
//!
//! ## Contract
//!
//! - `Fn(Handle:&git2::Repository) -> Option<git2::Oid>`: resolve
//!   `refs/remotes/Parent/HEAD` to its target commit, falling back to
//!   `Parent/HEAD` through `revparse_single`, or return `None`.
//! - `MUST NOT` guess a branch: only the parent's own `HEAD` answer is read
//!   (mechanism: `Option` from the two lookups).
//!
//! ## Limits
//!
//! - Does not fetch `Parent`; it reads the refs the last fetch left.
//! - Does not distinguish an unresolved symbolic ref from a missing
//!   remote-tracking ref; both return `None`.
//!
//! Because: a fetch that left no symbolic `Parent/HEAD` still resolves through
//! `Parent/HEAD`, so the caller never picks a branch by name.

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
