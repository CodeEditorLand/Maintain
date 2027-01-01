//! # DeriveEditor::Editor::Project::Contract::Span: One byte range in the source that was parsed.
//!
//! ## Contract
//!
//! - `ContractSpan`: One byte range in the source that was parsed.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Contract`; the parent module
//!   owns the shared contract.

/// One byte range in the source that was parsed.
///
/// A projection that names a member without saying where it is cannot be
/// audited: the reader has a fact and no way back to the text that produced
/// it. `VSCode-Derivation` requires every fact to carry its warrant, and the
/// span is the part of that warrant the producer can always supply.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContractSpan {
	/// The first byte of the construct.
	pub Start: u32,

	/// One past its last byte.
	pub End: u32,
}

// Canonical DeriveEditorContractSpan Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractSpanKind,
	"DeriveEditorContractSpan",
	ContractSpan,
	Columns = ["Start", "End"]
);

/// Canonical Container row for one ContractSpan.
pub type ContractSpanContainer = Carrier::Row<ContractSpanKind>;

impl ContractSpan {
	/// Wraps this ContractSpan row as one canonical Container row.
	pub fn As_Container(&self) -> ContractSpanContainer {
		ContractSpanContainer::From_Body(
			format!("DeriveEditorContractSpan:{}", self.Start),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};
