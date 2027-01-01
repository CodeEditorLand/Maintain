//! # DeriveEditor::Editor::Project::Contract::Projection: One selected source module, projected.
//!
//! ## Contract
//!
//! - `ContractProjection`: One selected source module, projected.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module
//!   owns the shared contract.

/// One selected source module, projected.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ContractProjection {
	/// The schema this projection was written as.
	pub Schema: String,

	/// Which source produced it, and the fingerprint that proves it.
	pub Source: SourceIdentity,

	/// The selected types and their operations.
	pub Module: Module,

	/// What the producer could and could not do.
	pub Diagnostic: Diagnostic,

	/// What produced this projection.
	///
	/// Without this the plan records what it was derived from but not what
	/// derived it, so a change to a lowering rule invalidates every downstream
	/// artifact with nothing in the plan to explain why. `Deterministic-
	/// Computation` rule 4 requires the implementation to be identified
	/// separately from its input; this is that identity.
	#[serde(default)]
	pub Generator: GeneratorIdentity,
}

/// Validates one ContractProjection row: Schema is required.
pub fn Validate_ContractProjection(
	Body: &ContractProjection,
) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorContractProjection: Schema is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorContractProjection Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractProjectionKind,
	"DeriveEditorContractProjection",
	ContractProjection,
	Columns = ["Schema", "Source", "Module", "Diagnostic", "Generator"],
	Validate = Validate_ContractProjection
);

/// Canonical Container row for one ContractProjection.
pub type ContractProjectionContainer = Carrier::Row<ContractProjectionKind>;

impl ContractProjection {
	/// Wraps this ContractProjection row as one canonical Container row.
	pub fn As_Container(&self) -> ContractProjectionContainer {
		ContractProjectionContainer::From_Body(
			format!("DeriveEditorContractProjection:{}", self.Schema),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::Contract::{
	Diagnostic::ContractDiagnostic as Diagnostic,
	GeneratorIdentity::ContractGeneratorIdentity as GeneratorIdentity,
	Module::ContractModule as Module,
	Schema::Const as Schema,
	SourceIdentity::ContractSourceIdentity as SourceIdentity,
};
