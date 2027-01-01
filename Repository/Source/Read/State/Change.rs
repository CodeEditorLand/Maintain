//! # Repository::Read::State::Change: one path a repository reports as different
//!
//! ## Contract
//!
//! - `Struct { Path, Kind }`: one changed path relative to the work tree and
//!   its single `Kind::ChangeKindEnum` difference.
//! - `MUST NOT` carry a bitmask or a message; a report gets one closed kind and
//!   the printing verb owns the wording (mechanism: type -
//!   `Kind::ChangeKindEnum`).
//!
//! ## Limits
//!
//! - Does not compute changes or classify libgit2 status bits; `Status` does
//!   that.
//! - Does not format a change for output.
//!
//! Cohesive mechanism: `StateChange` and the inline `Kind` module form one
//! change value; the path and its closed difference kind stay together.

pub mod Kind {
	//! # Repository::Read::State::Change::Kind: the closed set of differences a path carries
	//!
	//! ## Contract
	//!
	//! - `ChangeKindEnum`: the six differences a path can carry - `Added`,
	//!   `Modified`, `Deleted`, `Renamed`, `Untracked` and `Conflicted`.
	//! - `MUST NOT` carry a string or an ignored kind (mechanism: closed enum;
	//!   `Status` never produces one).
	//!
	//! ## Limits
	//!
	//! - Does not encode index and work tree separately; `Modified` covers
	//!   either.
	//! - Does not classify itself; `Status` chooses the variant from libgit2
	//!   status bits.

	/// Which kind of difference a path carries.
	#[derive(Debug, Clone, Copy, PartialEq, Eq)]
	pub enum ChangeKindEnum {
		/// Staged for the first time.
		Added,

		/// Changed since the last commit.
		Modified,

		/// Removed from the index or the work tree.
		Deleted,

		/// Moved to another path.
		Renamed,

		/// Present in the work tree and never added.
		Untracked,

		/// Left unresolved by a merge.
		Conflicted,
	}
}

/// One path a repository reports as different.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateChange {
	/// The path, relative to the work tree.
	pub Path: PathBuf,

	/// Which kind of difference the path carries.
	pub Kind: Kind::ChangeKindEnum,
}

// Canonical RepositoryStateChange Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateChangeKind,
	"RepositoryStateChange",
	StateChange,
	Columns = ["Path", "Kind"]
);

/// Canonical Container row for one StateChange.
pub type StateChangeContainer = Carrier::Row<StateChangeKind>;

impl StateChange {
	/// Wraps this StateChange row as one canonical Container row.
	pub fn As_Container(&self) -> StateChangeContainer {
		StateChangeContainer::From_Body(
			String::from("RepositoryStateChange"),
			self.clone(),
		)
	}
}

use std::path::PathBuf;
