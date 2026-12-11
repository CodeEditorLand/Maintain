//! # Repository::Identity::Split: a GitHub URL into owner and name
//!
//! ## What this is
//!
//! The `owner` and `repository` pair behind one remote URL, after the URL
//! has been normalised.
//!
//! ## Why it exists
//!
//! `Identity` caches the pair in git config, and `Configure` later assembles
//! a `Parent` URL from it. Composing `URL::Normalise` means the three GitHub
//! spellings are parsed once, and a URL that is not GitHub is refused before
//! it can become a nonsense pair.
//!
//! ## What it refuses
//!
//! - A non-GitHub URL: `None`, so the caller reports it instead of caching a
//!   guess.
//! - An empty owner or name: `None`, because a half pair is not an identity.
//!
//! Implementation detail: `Fn` is the only function here.

/// Split a GitHub URL into its owner and repository name.
pub fn Fn(Url:&str) -> Option<(String, String)> {
	let Normal = crate::Repository::URL::Normalise::Fn(Url)?;

	let Body = Normal.strip_prefix("ssh://git@github.com/")?;

	let (Owner, Name) = Body.trim_end_matches(".git").split_once('/')?;

	if Owner.is_empty() || Name.is_empty() {
		return None;
	}

	Some((Owner.to_string(), Name.to_string()))
}
