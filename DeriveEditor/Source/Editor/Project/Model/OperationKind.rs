//! # DeriveEditor::Editor::Project::Model::OperationKind: Whether an operation is reached through the type or through an instance.
//!
//! ## Contract
//!
//! - `ModelOperationKind`: Whether an operation is reached through the type or through an
//!   instance.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns the
//!   shared contract.

/// Whether an operation is reached through the type or through an instance.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelOperationKind {

	/// A static member: reached as `Type::name`.
	Static,

	/// An instance member: reached as `value.name()`.
	Instance,
}

use serde::{Deserialize, Serialize};
