//! # DeriveEditor::Editor::Project::Model::RecordField: One named value in a record literal.
//!
//! ## Contract
//!
//! - `Struct`: One named value in a record literal.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns the
//!   shared contract.

/// One named value in a record literal.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The key, in upstream spelling.
	pub Name:String,

	/// The value.
	pub Value:Expression,
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::Expression::Expression::Enum as Expression;
