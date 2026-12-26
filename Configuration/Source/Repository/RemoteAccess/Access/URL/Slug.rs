//! # Repository::RemoteAccess::Access::URL::Slug: the `owner/repository` pair a GitHub URL names
//!
//! ## Contract
//!
//! - `Fn(Handle:&git2::Repository) -> Option<String>`: read the `Source` remote
//!   URL, normalise it and return the `owner/repository` pair without the host,
//!   transport or `.git` suffix; `None` otherwise.
//! - `MUST` return `None` when `Source` has no URL or the URL is not a GitHub
//!   URL (mechanism: `?` on `Option` from `Remote::URL::Fn` and
//!   `Normalise::Fn`).
//!
//! ## Limits
//!
//! - Does not validate that the slug has both an owner and a repository
//!   segment.
//! - Does not strip only one `.git` suffix; `trim_end_matches` removes every
//!   trailing repetition.
//!
//! Because: `Rename`, `Default` and `Setting` all need the GitHub name of the
//! repository they act on, and one parse keeps every caller agreeing.

/// The `owner/repository` pair of the `Source` remote.
pub fn Fn(Handle:&git2::Repository) -> Option<String> {

	crate::Repository::RemoteAccess::Access::URL::Normalise::Fn(
		&crate::Repository::RemoteAccess::Access::Remote::URL::Fn(
			Handle, "Source",
		)?,
	)?
	.strip_prefix("ssh://git@github.com/")
	.map(|Body| Body.trim_end_matches(".git").to_string())
}
