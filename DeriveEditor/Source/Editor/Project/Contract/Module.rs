//! # DeriveEditor::Editor::Project::Contract::Module: The types one projection selects.
//!
//! ## Contract
//!
//! - `Struct`: The types one projection selects.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module owns
//!   the shared contract.

/// The types one projection selects.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Struct {
	/// The selected types, in source order.
	pub Type:Vec<Type>,
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::Model::Type::Struct as Type;
