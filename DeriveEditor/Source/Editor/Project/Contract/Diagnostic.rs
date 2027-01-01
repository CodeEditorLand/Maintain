//! # DeriveEditor::Editor::Project::Contract::Diagnostic: What the producer managed to do with one module.
//!
//! ## Contract
//!
//! - `ContractDiagnostic`: What the producer managed to do with one module.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module
//!   owns the shared contract.

/// What the producer managed to do with one module.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ContractDiagnostic {
	/// How many symbols the producer saw (fields, operations, variants or
	/// one service).
	pub Symbol: usize,

	/// How many symbols were supported (lowered operations, variants or the
	/// service).
	pub Supported: usize,

	/// How many operations were refused; their reasons are in `Note`.
	pub Unsupported: usize,

	/// Everything a reader needs to judge the projection, in order.
	pub Note: Vec<String>,
}

// Canonical DeriveEditorContractDiagnostic Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractDiagnosticKind,
	"DeriveEditorContractDiagnostic",
	ContractDiagnostic,
	Columns = ["Symbol", "Supported", "Unsupported", "Note"]
);

/// Canonical Container row for one ContractDiagnostic.
pub type ContractDiagnosticContainer = Carrier::Row<ContractDiagnosticKind>;

impl ContractDiagnostic {
	/// Wraps this ContractDiagnostic row as one canonical Container row.
	pub fn As_Container(&self) -> ContractDiagnosticContainer {
		ContractDiagnosticContainer::From_Body(
			format!("DeriveEditorContractDiagnostic:{}", self.Symbol),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
