//! # DocumentationCore::Scope: which trees a pass covers
//!
//! ## What this is
//!
//! One `Element` directory listing turned into the list of targets: every
//! Element that carries both a `Cargo.toml` and a `Documentation/Rust`
//! directory, then the workspace aggregate.
//!
//! ## Why it exists
//!
//! A render that discovers its own targets cannot be reviewed before it runs,
//! and a target list kept in a second file drifts from the tree. Deriving the
//! list from the two paths that must both exist means an Element is in scope
//! exactly when a render could write its tree, and the TypeScript Elements -
//! which carry no manifest - drop out without being named.
//!
//! ## What it refuses
//!
//! - A hard-coded Element list: the tree answers, not a table.
//! - An Element with no `Documentation/Rust`: a render would write into the
//!   crate root, so the Element is skipped rather than guessed at.
//! - A recursive walk: this is one directory listing, and the aggregate is one
//!   path.
//!
//! Implementation detail: `Covers::Fn` is used by `Resolve::Fn` alone.

pub mod Resolve;

mod Covers;

/// One rustdoc tree a pass covers.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The Element's name, or `aggregate` for the workspace tree.
	pub Name:String,

	/// The directory cargo runs in.
	pub Directory:PathBuf,
}

use std::path::{Path, PathBuf};
