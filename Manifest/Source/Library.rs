//! # Manifest: one declared dependency file and the entries it holds
//!
//! ## Contract
//!
//! - `ManifestManifest`: one manifest: absolute `Path` and `Directory`, `Scope`
//!   relative to the Land root, `Kind`, and `Dependent`.
//! - `MUST` store an absolute `Path`, a forward-slash `Scope` and a
//!   `Kind::ManifestKindEnum`; discovery decides `Dependent` once.
//! - Refuses a fourth ecosystem: `Kind::ManifestKindEnum` has exactly `Cargo`,
//!   `NPM` and `Python` (mechanism: enum type).
//! - Refuses a relative path or re-derived scope: callers read the recorded
//!   fields (mechanism: type).
//!
//! ## Limits
//!
//! - Does not validate that `Path` exists or that `Scope` matches `Directory`.
//! - Does not classify a file; discovery supplies `Kind` and `Dependent`.
//!
//! Because: the scanner, writer and report speak one type instead of raw
//! lines and parsed JSON.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Lexeme;

pub mod Bare;

pub mod Cargo;

pub mod Kind;

pub mod Lock;

pub mod NPM;

/// One manifest the policy lets the pass see.
#[derive(Debug, Clone)]
pub struct ManifestManifest {
	/// The absolute path of the manifest file.
	pub Path: PathBuf,

	/// The absolute directory that owns the manifest.
	pub Directory: PathBuf,

	/// The directory relative to the Land root, with forward slashes.
	pub Scope: String,

	/// Which ecosystem owns the file.
	pub Kind: Kind::ManifestKindEnum,

	/// Whether the file sits inside the vendored fork tree.
	pub Dependent: bool,
}

/// Validates one ManifestManifest row: Scope is required.
pub fn Validate_ManifestManifest(
	Body: &ManifestManifest,
) -> Result<(), String> {
	if Body.Scope.trim().is_empty() {
		return Err(String::from(
			"ManifestManifestManifest: Scope is required",
		));
	}

	Ok(())
}

// Canonical ManifestManifestManifest Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ManifestManifestKind,
	"ManifestManifestManifest",
	ManifestManifest,
	Columns = ["Path", "Directory", "Scope", "Kind", "Dependent"],
	Validate = Validate_ManifestManifest
);
/// Canonical Container row for one ManifestManifest.
pub type ManifestManifestContainer = Carrier::Row<ManifestManifestKind>;

impl ManifestManifest {
	/// Wraps this ManifestManifest row as one canonical Container row.
	pub fn As_Container(&self) -> ManifestManifestContainer {
		ManifestManifestContainer::From_Body(
			format!("ManifestManifestManifest:{}", self.Scope),
			self.clone(),
		)
	}
}

use std::path::PathBuf;
