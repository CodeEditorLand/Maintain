//! # DeriveReverse::Reverse::Project::Derived::Struct: the reverse derivation outcome
//!
//! ## Contract
//!
//! - `ProjectDerived`: the emitted reverse route rows and the ExtHost protocol
//!   projection produced by one redb fact read.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Derived`; the parent module
//!   owns the shared contract.

/// The reverse derivation outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDerived {
	/// The emitted reverse route rows, sorted by `Key` then `Kind`.
	pub Rows: Vec<Route::Struct::ProjectRoute>,

	/// The ExtHost proxy and interface shape projection selected from the same
	/// Rest fact rows.
	pub Protocol: Protocol::Struct::ProjectProtocol,
}

// Canonical DeriveReverseProjectDerived Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectDerivedKind,
	"DeriveReverseProjectDerived",
	ProjectDerived,
	Columns = ["Rows", "Protocol"]
);

/// Canonical Container row for one ProjectDerived.
pub type ProjectDerivedContainer = Carrier::Row<ProjectDerivedKind>;

impl ProjectDerived {
	/// Wraps this ProjectDerived row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectDerivedContainer {
		ProjectDerivedContainer::From_Body(
			String::from("DeriveReverseProjectDerived"),
			self.clone(),
		)
	}
}

use crate::Reverse::Project::{Protocol, Route};
