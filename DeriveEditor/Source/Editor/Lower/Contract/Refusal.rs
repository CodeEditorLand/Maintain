//! # DeriveEditor::Editor::Lower::Contract::Refusal: Why one construct was not lowered.
//!
//! ## Contract
//!
//! - `ContractRefusal`: Why one construct was not lowered.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Contract`; the parent module
//!   owns the shared contract.

/// Why one construct was not lowered.
///
/// A refusal is data, not a panic: the producer records the reason on the
/// member and keeps going, so one unsupported member does not cost the
/// whole projection.
#[derive(Debug, Clone)]
pub struct ContractRefusal {
	/// What could not be expressed, in the reader's terms.
	pub Reason: String,
}

#[path = "Refusal/ImplDisplay.rs"]
pub mod ImplDisplay;

#[path = "Refusal/New.rs"]
pub mod New;

/// Validates one ContractRefusal row: Reason is required.
pub fn Validate_ContractRefusal(Body: &ContractRefusal) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorContractRefusal: Reason is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorContractRefusal Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractRefusalKind,
	"DeriveEditorContractRefusal",
	ContractRefusal,
	Columns = ["Reason"],
	Validate = Validate_ContractRefusal
);

/// Canonical Container row for one ContractRefusal.
pub type ContractRefusalContainer = Carrier::Row<ContractRefusalKind>;

impl ContractRefusal {
	/// Wraps this ContractRefusal row as one canonical Container row.
	pub fn As_Container(&self) -> ContractRefusalContainer {
		ContractRefusalContainer::From_Body(
			format!("DeriveEditorContractRefusal:{}", self.Reason),
			self.clone(),
		)
	}
}
