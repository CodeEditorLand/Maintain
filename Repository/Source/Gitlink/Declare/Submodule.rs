//! # Repository::Gitlink::Declare::Submodule: one submodule a repository declares
//!
//! ## Contract
//!
//! - `Struct { Name, Path, URL, Ignored, Initialised }`: one `.gitmodules`
//!   section - its name, path, remote, ignore rule, and whether a repository
//!   exists on disk.
//! - `MUST` keep `Path` relative to the work tree that declares it (mechanism:
//!   the field is the literal `.gitmodules` path).
//! - `MUST NOT` conflate declaration with checkout: `Initialised` carries the
//!   presence of a repository separately from the declaration.
//!
//! ## Limits
//!
//! - Does not guarantee `URL` is non-empty; `Submodules::Fn` defaults a missing
//!   `url` key to an empty string.
//! - Does not resolve `Path` to an absolute path or check that it exists.
//! - Does not carry the gitlink commit; the declaration alone does not name
//!   one.
//!
//! Because: `.gitmodules` is committed, so a clone always carries the
//! declaration, while the repository underneath it exists only once the
//! submodule has been initialised.

/// One submodule a repository declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclareSubmodule {
	/// The section name the declaration uses.
	pub Name: String,

	/// The path, relative to the work tree that declares it.
	pub Path: PathBuf,

	/// The remote the submodule is cloned from.
	pub URL: String,

	/// Whether git ignores this submodule's changes.
	pub Ignored: bool,

	/// Whether the submodule has a repository of its own on disk.
	pub Initialised: bool,
}

/// Validates one DeclareSubmodule row: Name is required.
pub fn Validate_DeclareSubmodule(
	Body: &DeclareSubmodule,
) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"RepositoryDeclareSubmodule: Name is required",
		));
	}

	Ok(())
}

// Canonical RepositoryDeclareSubmodule Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	DeclareSubmoduleKind,
	"RepositoryDeclareSubmodule",
	DeclareSubmodule,
	Columns = ["Name", "Path", "URL", "Ignored", "Initialised"],
	Validate = Validate_DeclareSubmodule
);

/// Canonical Container row for one DeclareSubmodule.
pub type DeclareSubmoduleContainer = Carrier::Row<DeclareSubmoduleKind>;

impl DeclareSubmodule {
	/// Wraps this DeclareSubmodule row as one canonical Container row.
	pub fn As_Container(&self) -> DeclareSubmoduleContainer {
		DeclareSubmoduleContainer::From_Body(
			format!("RepositoryDeclareSubmodule:{}", self.Name),
			self.clone(),
		)
	}
}

use std::path::PathBuf;
