//! # Repository::Read::State::Report: everything one repository reports about itself
//!
//! ## Contract
//!
//! - `StateReportRow`: one repository, its differing paths, and its declared
//!   submodules.
//! - `MUST NOT` own a repository handle; every field is a value (mechanism:
//!   field types).
//!
//! ## Limits
//!
//! - Does not compute totals or span more than one repository; counting is the
//!   caller's job.
//! - Does not sort or validate `Changes`; ordering is the producer's.

/// Everything one repository reports about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateReportRow {
	/// The repository this report describes.
	pub Repository: crate::RepositoryRepository,

	/// Every path that differs; `Status` produces this sorted by path.
	pub Changes: Vec<crate::Read::State::Change::StateChange>,

	/// Every submodule the repository declares.
	pub Submodules: Vec<crate::Gitlink::Declare::Submodule::DeclareSubmodule>,
}

// Canonical RepositoryStateReportRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	StateReportRowKind,
	"RepositoryStateReportRow",
	StateReportRow,
	Columns = ["Repository", "Changes", "Submodules"]
);

/// Canonical Container row for one StateReportRow.
pub type StateReportRowContainer = Carrier::Row<StateReportRowKind>;

impl StateReportRow {
	/// Wraps this StateReportRow row as one canonical Container row.
	pub fn As_Container(&self) -> StateReportRowContainer {
		StateReportRowContainer::From_Body(
			String::from("RepositoryStateReportRow"),
			self.clone(),
		)
	}
}
