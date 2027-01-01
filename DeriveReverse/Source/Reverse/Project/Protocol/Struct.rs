//! # DeriveReverse::Reverse::Project::Protocol::Struct: the selected ExtHost protocol projection
//!
//! ## Contract
//!
//! - `ProjectProtocol`: the `ExtHost*` proxy rows and the `ExtHost*` interface
//!   shape rows selected from the Rest fact rows.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Project::Protocol`; the parent module
//!   owns the shared contract.

/// The selected ExtHost protocol projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectProtocol {
	/// The `ExtHost*` proxy rows, sorted by `ID` then `Interface`.
	pub Proxies: Vec<Proxy::ProtocolProxy>,

	/// The `ExtHost*` interface shape rows, sorted by `Name`.
	pub Shapes: Vec<Shape::ProtocolShapeRow>,
}

// Canonical DeriveReverseProjectProtocol Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectProtocolKind,
	"DeriveReverseProjectProtocol",
	ProjectProtocol,
	Columns = ["Proxies", "Shapes"]
);

/// Canonical Container row for one ProjectProtocol.
pub type ProjectProtocolContainer = Carrier::Row<ProjectProtocolKind>;

impl ProjectProtocol {
	/// Wraps this ProjectProtocol row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectProtocolContainer {
		ProjectProtocolContainer::From_Body(
			String::from("DeriveReverseProjectProtocol"),
			self.clone(),
		)
	}
}

use crate::Reverse::Project::Protocol::{Proxy, Shape};
