//! # DeriveEditor::Editor::Project::Model::Service: One service identity.
//!
//! ## Contract
//!
//! - `Struct`: One service identity.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns the
//!   shared contract.

/// One service identity.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The exported name, e.g. `ICommandService`.
	pub Name:String,

	/// The identity string, e.g. `commandService`.
	///
	/// This is the value that crosses the dependency graph, so it is kept
	/// exactly as written.
	pub Identity:String,

	/// The contract the decorator was parameterised with, e.g.
	/// `ICommandService`.
	pub Contract:String,
}

use serde::{Deserialize, Serialize};
