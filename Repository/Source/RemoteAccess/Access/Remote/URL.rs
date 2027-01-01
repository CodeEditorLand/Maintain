//! # Repository::RemoteAccess::Access::Remote::URL: one remote's URL, when it has one
//!
//! ## Contract
//!
//! - `Fn(Handle: &git2::Repository, Name: &str) -> Option<String>`: return the
//!   URL of remote `Name`, or `None` when the remote or its URL cannot be read.
//! - `MUST NOT` return an empty string for an absent remote (mechanism:
//!   `Option` chain).
//!
//! ## Limits
//!
//! - Does not validate the URL or distinguish a fetch URL from a push URL.

/// The URL a named remote carries, if readable.
pub fn Fn(Handle: &git2::Repository, Name: &str) -> Option<String> {
	Handle.find_remote(Name).ok()?.url().ok().map(str::to_string)
}
