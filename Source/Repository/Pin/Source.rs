//! # Repository::Pin::Source: the fork remote a submodule verifies against
//!
//! ## What this is
//!
//! The `Source` remote's URL of an initialised submodule, when it carries
//! one.
//!
//! ## Why it exists
//!
//! A pin is only safe when the remote the parent records can serve the
//! child's commit, and `Source` is the copy this tree publishes to. The
//! lookup is one chain, separate from the index write that consumes it.
//!
//! ## What it refuses
//!
//! - A submodule with no `Source` remote: `None`, so `Pin` falls back to the
//!   declared `.gitmodules` URL.
//!
//! Implementation detail: `Fn` is the only function here.

/// The `Source` remote's URL, when the submodule carries one.
pub fn Fn(Handle:&git2::Repository) -> Option<String> {
	Handle
		.find_remote("Source")
		.ok()
		.and_then(|Each| Each.url().ok().map(str::to_string))
}
