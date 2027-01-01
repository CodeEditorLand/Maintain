//! # DeriveEditor::Editor::Extract::Contract::Found: What one walk of the program produced.
//!
//! ## Contract
//!
//! - `ContractFound`: What one walk of the program produced.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Extract::Contract`; the parent module
//!   owns the shared contract.

/// What one walk of the program produced.
#[derive(Clone)]
pub struct ContractFound {
	/// The selected types.
	pub Module: Module,

	/// What the walk could and could not do.
	pub Diagnostic: Diagnostic,
}

// Canonical DeriveEditorContractFound Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractFoundKind,
	"DeriveEditorContractFound",
	ContractFound,
	Columns = ["Module", "Diagnostic"]
);

/// Canonical Container row for one ContractFound.
pub type ContractFoundContainer = Carrier::Row<ContractFoundKind>;

impl ContractFound {
	/// Wraps this ContractFound row as one canonical Container row.
	pub fn As_Container(&self) -> ContractFoundContainer {
		ContractFoundContainer::From_Body(
			String::from("DeriveEditorContractFound"),
			self.clone(),
		)
	}
}

use crate::Editor::Project::Contract::{
	Diagnostic::ContractDiagnostic as Diagnostic,
	Module::ContractModule as Module,
};
