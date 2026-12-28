//! # Repository::RemoteAccess::Access::URL::Normalise: one GitHub URL, one spelling
//!
//! ## Contract
//!
//! - `Fn(URL:&str) -> Option<String>`: trim `URL`, strip one of the scp
//!   (`git@github.com:`), `https://github.com/` or `ssh://git@github.com/`
//!   prefixes, drop trailing slashes, append `.git` when absent and return the
//!   `ssh://git@github.com/<owner>/<repo>.git` spelling; `None` otherwise.
//! - `MUST` return `None` for a non-GitHub host or an empty body (mechanism:
//!   `match` on the prefixes, `if Body.is_empty()`).
//!
//! ## Limits
//!
//! - Does not verify that the body has both an owner and a repository segment;
//!   any non-empty body is accepted.
//! - Does not rewrite a URL whose host is not `github.com`, whatever its
//!   spelling.
//!
//! Because: a remote URL is written by whoever cloned the repository, so the
//! same fork can appear in three spellings.

/// Rewrite one GitHub URL into the canonical `ssh://` spelling.
pub fn Fn(URL:&str) -> Option<String> {

	let Trimmed = URL.trim();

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

	Some(format!(
		"ssh://git@github.com/{}",

		(match Body.ends_with(".git") {
			true => Body.to_string(),

			false => format!("{}.git", Body),
		})
	))
}
