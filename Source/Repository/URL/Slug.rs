//! # Repository::URL::Slug: the `owner/repository` pair a GitHub URL names
//!
//! ## What this is
//!
//! The owner and repository of a repository's `Source` remote, without the
//! host, the transport or the `.git` suffix.
//!
//! ## Why it exists
//!
//! `Rename`, `Default` and `Setting` all need the GitHub name of the
//! repository they are acting on, and each carried its own copy of the
//! parse. Composing `Normalise` with the prefix strip means a URL is
//! classified once and every caller agrees about what the slug is.
//!
//! ## What it refuses
//!
//! - A repository with no `Source` remote: `None`, because there is no fork
//!   to name.
//! - A non-GitHub URL: `None`, because another host's path is not a GitHub
//!   slug.
//!
//! Implementation detail: `Fn` is the only function here.

/// The `owner/repository` pair of the `Source` remote.
pub fn Fn(Handle:&git2::Repository) -> Option<String> {
	let Url = Handle
		.find_remote("Source")
		.ok()
		.and_then(|Each| Each.url().ok().map(|Each| Each.to_string()))?;

	let Normal = crate::Repository::URL::Normalise::Fn(&Url)?;

	Normal
		.strip_prefix("ssh://git@github.com/")
		.map(|Body| Body.trim_end_matches(".git").to_string())
}
