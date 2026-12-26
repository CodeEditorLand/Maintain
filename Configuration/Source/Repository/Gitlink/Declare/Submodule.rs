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
pub struct Struct {

	/// The section name the declaration uses.
	pub Name:String,

	/// The path, relative to the work tree that declares it.
	pub Path:PathBuf,

	/// The remote the submodule is cloned from.
	pub URL:String,

	/// Whether git ignores this submodule's changes.
	pub Ignored:bool,

	/// Whether the submodule has a repository of its own on disk.
	pub Initialised:bool,
}

use std::path::PathBuf;
