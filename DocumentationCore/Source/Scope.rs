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
pub struct DocumentationScope {

	/// The Element's name, or `aggregate` for the workspace tree.
	pub Name: String,

	/// The directory cargo runs in.
	pub Directory: PathBuf,
}

/// Validates one DocumentationScope row: Name is required.
pub fn Validate_DocumentationScope(
	Body: &DocumentationScope,
) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DocumentationCoreDocumentationScope: Name is required",
		));
	}

	Ok(())
}

// Canonical DocumentationCoreDocumentationScope Container kind (`Body =
// Struct`).
Carrier::Define_Container_Kind!(
	DocumentationScopeKind,

	"DocumentationCoreDocumentationScope",

	DocumentationScope,

	Columns = ["Name", "Directory"],

	Validate = Validate_DocumentationScope
);

/// Canonical Container row for one DocumentationScope.
pub type DocumentationScopeContainer = Carrier::Row<DocumentationScopeKind>;

impl DocumentationScope {

	/// Wraps this DocumentationScope row as one canonical Container row.
	pub fn As_Container(&self) -> DocumentationScopeContainer {
		DocumentationScopeContainer::From_Body(
			format!("DocumentationCoreDocumentationScope:{}", self.Name),

			self.clone(),
		)
	}
}

use std::path::PathBuf;
