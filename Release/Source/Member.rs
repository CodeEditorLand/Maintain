//! # Release::Member: one workspace member that declares its own version
//!
//! ## Contract
//!
//! - `Struct { Path, Name, Version }`: one workspace member manifest a release
//!   would rewrite, the package name it declares, and the version it holds
//!   before the release.
//!
//! ## Limits
//!
//! - Does not resolve a version or check it against a registry.
//! - Does not represent a directory; `Path` is the manifest file.
//! - Does not count members; the caller counts the rows.

/// One workspace member a release would rewrite.
#[derive(Debug, Clone)]
pub struct ReleaseMember {

	/// The manifest the member declares itself in.
	pub Path: PathBuf,

	/// The package name the manifest declares.
	pub Name: String,

	/// The version the manifest holds before the release.
	pub Version: String,
}

/// Validates one ReleaseMember row: Name is required.
pub fn Validate_ReleaseMember(Body: &ReleaseMember) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from("ReleaseReleaseMember: Name is required"));
	}

	Ok(())
}

// Canonical ReleaseReleaseMember Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ReleaseMemberKind,

	"ReleaseReleaseMember",

	ReleaseMember,

	Columns = ["Path", "Name", "Version"],

	Validate = Validate_ReleaseMember
);

/// Canonical Container row for one ReleaseMember.
pub type ReleaseMemberContainer = Carrier::Row<ReleaseMemberKind>;

impl ReleaseMember {

	/// Wraps this ReleaseMember row as one canonical Container row.
	pub fn As_Container(&self) -> ReleaseMemberContainer {
		ReleaseMemberContainer::From_Body(
			format!("ReleaseReleaseMember:{}", self.Name),

			self.clone(),
		)
	}
}

use std::path::PathBuf;
