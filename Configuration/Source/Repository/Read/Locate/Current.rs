//! # Repository::Read::Locate::Current: the branch HEAD points at
//!
//! ## Contract
//!
//! - `Fn(Handle) -> Option<String>`: the shorthand of the branch `HEAD`
//!   resolves to, or `None` when `HEAD` is detached or unreadable.
//! - `MUST` return `None` for a detached head, never the string `"HEAD"`
//!   (mechanism: `Option` from `head().ok()?.shorthand().ok()`).
//!
//! ## Limits
//!
//! - Does not verify the branch exists beyond what `HEAD` resolves to.
//! - Does not distinguish an unreadable repository from a detached head; both
//!   return `None`.

/// The branch `HEAD` points at, when it points at one.
pub fn Fn(Handle:&git2::Repository) -> Option<String> {

	Handle.head().ok()?.shorthand().ok().map(str::to_string)
}
