//! # DeriveEditor::Editor::Project::Contract::Module: The types one projection selects.
//!
//! ## Contract
//!
//! - `ContractModule`: The types one projection selects.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module
//!   owns the shared contract.

/// The types one projection selects.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ContractModule {
	/// The selected types, in source order.
	pub Type: Vec<Type>,
}

// Canonical DeriveEditorContractModule Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractModuleKind,
	"DeriveEditorContractModule",
	ContractModule,
	Columns = ["Type"]
);

/// Canonical Container row for one ContractModule.
pub type ContractModuleContainer = Carrier::Row<ContractModuleKind>;

impl ContractModule {
	/// Wraps this ContractModule row as one canonical Container row.
	pub fn As_Container(&self) -> ContractModuleContainer {
		ContractModuleContainer::From_Body(
			String::from("DeriveEditorContractModule"),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::Model::Type::ProjectModelRow as Type;
