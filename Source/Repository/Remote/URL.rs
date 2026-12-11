//! # Repository::Remote::URL: one remote's URL, when it has one
//!
//! ## What this is
//!
//! The URL a named remote carries, or `None` when the remote is absent or
//! its URL is not UTF-8.
//!
//! ## Why it exists
//!
//! Three verbs read this fact with the same chain. One definition means an
//! absent remote and a remote with no URL cannot be told apart by one verb
//! and conflated by another.
//!
//! ## What it refuses
//!
//! - A guess: a remote that is absent is `None`, never an empty string.
//!
//! Implementation detail: `Fn` is the only function here.

/// The URL a named remote carries.
pub fn Fn(Handle:&git2::Repository, Name:&str) -> Option<String> {
	Handle
		.find_remote(Name)
		.ok()?
		.url()
		.ok()
		.map(str::to_string)
}
