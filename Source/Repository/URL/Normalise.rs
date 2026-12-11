//! # Repository::URL::Normalise: one GitHub URL, one spelling
//!
//! ## What this is
//!
//! The rewrite from any GitHub URL form this tree carries - scp-style
//! `git@github.com:`, `https://github.com/`, or `ssh://git@github.com/` - to
//! the canonical `ssh://git@github.com/<owner>/<repo>.git` spelling.
//!
//! ## Why it exists
//!
//! A remote URL is written by whoever cloned the repository, so the same
//! fork can appear in three spellings. Normalising in one place means
//! `Configure` and `Transport` agree about what "already correct" means,
//! and a trailing slash or a missing `.git` cannot survive one verb and be
//! rewritten by the other.
//!
//! ## What it refuses
//!
//! - A non-GitHub URL: returns `None`, because another host may spell its
//!   ssh user and path differently.
//! - An empty body: returns `None` rather than emitting a repository-less
//!   URL.
//!
//! Implementation detail: `Fn` is the only function here.

/// Rewrite one GitHub URL into the canonical `ssh://` spelling.
pub fn Fn(Url:&str) -> Option<String> {
	let Trimmed = Url.trim();

	let Body = match [
		Trimmed.strip_prefix("git@github.com:"),
		Trimmed.strip_prefix("https://github.com/"),
		Trimmed.strip_prefix("ssh://git@github.com/"),
	]
	.iter()
	.find_map(|Each| *Each)
	{
		Some(Found) => Found,

		None => return None,
	};

	let Body = Body.trim_end_matches('/');

	if Body.is_empty() {
		return None;
	}

	let Body = match Body.ends_with(".git") {
		true => Body.to_string(),

		false => format!("{}.git", Body),
	};

	Some(format!("ssh://git@github.com/{}", Body))
}
