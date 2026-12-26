//! # Run::Lifecycle::Process::Orchestrate::Launch::Watcher::Skip: directory names the watcher never descends into
//!
//! ## Contract
//!
//! - `Fn(Name) -> bool`: true for build output and dependency directories a
//!   hot-reload watch must not follow.
//!
//! ## Limits
//!
//! - Matches a directory's own name at any depth; a file of the same name is
//!   still observed.

/// Whether a watched directory entry is skipped.
pub fn Fn(Name:&str) -> bool {
	matches!(
		Name,
		".git" | "node_modules" | "Target" | "target" | ".turbo" | ".next"
	)
}
