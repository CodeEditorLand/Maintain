//! # Dependency::Crate_Pin: one pinned Cargo crate version row
//!
//! ## Contract
//!
//! - `Struct`: one pinned crate: `Name`, bare `Version` (no leading `=`) and
//!   `Section`, projected from the root `Cargo.toml`
//!   `[workspace.dependencies]` and `[patch.crates-io]` tables by
//!   `Dependency::Project`.
//! - `Section::As_Str`: the canonical Cargo table spelling, either
//!   `workspace.dependencies` or `patch.crates-io`.
//! - `MUST` keep external crate names verbatim, including `oxc_*` and
//!   `tauri-*`.
//!
//! ## Limits
//!
//! - Does not parse a semantic version; the string is kept as the manifest
//!   holds it.
//! - No authored crate table lives here; `Project::Cargo_Pins` reads the root
//!   `Cargo.toml`.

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
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {
	/// The dependency key as written in `Cargo.toml`.
	pub Name:String,

	/// The pinned version without the leading `=`.
	pub Version:String,

	/// The Cargo table that pins it.
	pub Section:Section,
}
