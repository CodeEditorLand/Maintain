//! # Repository: one git repository and what a pass reports about it
//!
//! ## Contract
//!
//! - `Struct { Path, Name }`: the work tree path (never the `.git` directory)
//!   and the directory name a report prints.
//! - `MUST NOT` cross a `git2` handle: no `git2` type is held here (mechanism:
//!   type - only `PathBuf` and `String`).
//! - `MUST NOT` contain behaviour: no function, file read or process spawn
//!   lives here.
//!
//! ## Limits
//!
//! - Does not guarantee `Path` is canonicalised; the caller supplies it.
//! - Does not render a repository; verbs own printing.
//! - Child modules own every repository operation and relation.

#[macro_use]
pub mod Lexeme;

pub mod Gitlink;

pub mod Read;

pub mod RemoteAccess;

pub mod Upkeep;

pub mod Integration;

/// The work tree of one repository and the name a report prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryRepository {

	/// The resolved work tree, never the `.git` directory.
	pub Path: PathBuf,

	/// The directory name of the work tree.
	pub Name: String,
}

/// Validates one RepositoryRepository row: Name is required.
pub fn Validate_RepositoryRepository(
	Body: &RepositoryRepository,
) -> Result<(), String> {

	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"RepositoryRepositoryRepository: Name is required",
		));
	}

	Ok(())
}

// Canonical RepositoryRepositoryRepository Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	RepositoryRepositoryKind,

	"RepositoryRepositoryRepository",

	RepositoryRepository,

	Columns = ["Path", "Name"],

	Validate = Validate_RepositoryRepository
);

/// Canonical Container row for one RepositoryRepository.
pub type RepositoryRepositoryContainer = Carrier::Row<RepositoryRepositoryKind>;

impl RepositoryRepository {

	/// Wraps this RepositoryRepository row as one canonical Container row.
	pub fn As_Container(&self) -> RepositoryRepositoryContainer {
		RepositoryRepositoryContainer::From_Body(
			format!("RepositoryRepositoryRepository:{}", self.Name),

			self.clone(),
		)
	}
}

use std::path::PathBuf;
