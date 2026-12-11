//! # Repository::Configure::Held: the URL the fork remote already holds
//!
//! ## What this is
//!
//! The first of `Source` and `origin` that carries a URL, in that order.
//!
//! ## Why it exists
//!
//! A repository in this tree was cloned either by the current convention
//! (`Source`) or by the older one (`origin`). `Configure` needs the URL
//! before it can decide whether the repository is already correct, and
//! reading it is one `find_map` rather than a nested `if let` chain.
//!
//! ## What it refuses
//!
//! - A remote that is absent or carries no URL: `None`, so the caller can
//!   report the repository as one with no fork remote.
//!
//! Implementation detail: `Fn` is the only function here.

/// The URL the fork remote currently holds, from `Source` or `origin`.
pub fn Fn(Handle:&git2::Repository) -> Option<String> {
	["Source", "origin"].iter().find_map(|Name| {
		Handle
			.find_remote(Name)
			.ok()
			.and_then(|Each| Each.url().ok().map(str::to_string))
	})
}
