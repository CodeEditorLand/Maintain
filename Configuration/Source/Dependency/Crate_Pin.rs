//! # Dependency::Crate_Pin: one pinned Cargo crate version and the table that pins it
//!
//! ## Contract
//!
//! - `Struct`: one pinned crate: `Name`, bare `Version` (no leading `=`) and
//!   `Section`.
//! - `Section::As_Str`: the canonical Cargo table spelling, either
//!   `workspace.dependencies` or `patch.crates-io`.
//! - `MUST` keep external crate names verbatim, including `oxc_*` and
//!   `tauri-*`.
//!
//! ## Limits
//!
//! - Does not parse a semantic version; the string is kept as the manifest
//!   holds it.
//! - Does not read `Cargo.toml`; `Project::Cargo_Table` reads it.

/// Which Cargo table pins a crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Section {
	/// `[workspace.dependencies]`.
	Workspace,

	/// `[patch.crates-io]`.
	Patch,
}

impl Section {
	/// The canonical Cargo table spelling.
	pub fn As_Str(self) -> &'static str {
		match self {
			Section::Workspace => "workspace.dependencies",

			Section::Patch => "patch.crates-io",
		}
	}
}

/// One pinned Cargo crate version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Struct {
	/// The dependency key as written in `Cargo.toml`.
	pub Name:&'static str,

	/// The pinned version without the leading `=`.
	pub Version:&'static str,

	/// The Cargo table that pins it.
	pub Section:Section,
}
