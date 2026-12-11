//! # Repository::Current: the branch HEAD points at
//!
//! ## What this is
//!
//! The shorthand of the branch `HEAD` resolves to, or `None` for a detached
//! head.
//!
//! ## Why it exists
//!
//! `Save` read this fact three times with its own chain: once to name the
//! branch a pin is pushed from, once to decide whether a push can happen at
//! all, and once in its own helper. One definition means a detached head is
//! the same absence everywhere.
//!
//! ## What it refuses
//!
//! - A detached head: `None`, never the string `HEAD` as if it were a
//!   branch name.
//!
//! Implementation detail: `Fn` is the only function here.

/// The branch `HEAD` points at, when it points at one.
pub fn Fn(Handle:&git2::Repository) -> Option<String> {
	Handle
		.head()
		.ok()?
		.shorthand()
		.ok()
		.map(str::to_string)
}
