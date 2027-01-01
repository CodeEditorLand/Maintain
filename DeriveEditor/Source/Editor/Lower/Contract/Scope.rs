//! # DeriveEditor::Editor::Lower::Contract::Scope: The names one body may refer to, and the type of each.
//!
//! ## Contract
//!
//! - `ContractScopeRow`: The names one body may refer to, and the type of each.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Lower::Contract`; the parent module
//!   owns the shared contract.

/// The names one body may refer to, and the type of each.
///
/// The sets grow as `Block` walks its statements, so a local is visible only
/// after the statement that binds it and only inside its own block.
#[derive(Clone)]
pub struct ContractScopeRow {
	/// The operation's own parameters, by name.
	pub Parameter: BBTreeMap<String, String>,

	/// The operations this projection realised, by name, with their results.
	pub Operation: BBTreeMap<String, String>,

	/// The parameter types each realised operation declares.
	pub Signature: BBTreeMap<String, Vec<String>>,

	/// The names bound earlier in the block being lowered, with their types.
	pub Local: BBTreeMap<String, String>,

	/// Every type this projection carries, by name, with its fields.
	///
	/// A dependency's type is as real as the selected one: `Range` constructs
	/// a `Position`, and the only place that field order is known is here.
	pub Known: BBTreeMap<String, BBTreeMap<String, String>>,

	/// The selected type's name.
	pub Owner: String,

	/// The result type the operation being lowered declared.
	///
	/// A `number` result is `I32`, and a `U32` subtraction that produces it
	/// must be coerced with the same `ToInt32` semantics `| 0` already uses.
	pub Return: String,
}

#[path = "Scope/Known.rs"]
pub mod Known;

#[path = "Scope/Name.rs"]
pub mod Name;

#[path = "Scope/TypeOf.rs"]
pub mod TypeOf;

/// Validates one ContractScopeRow row: Owner is required.
pub fn Validate_ContractScopeRow(
	Body: &ContractScopeRow,
) -> Result<(), String> {
	if Body.Owner.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorContractScopeRow: Owner is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorContractScopeRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractScopeRowKind,
	"DeriveEditorContractScopeRow",
	ContractScopeRow,
	Columns = [
		"Parameter",
		"Operation",
		"Signature",
		"Local",
		"Known",
		"Owner",
		"Return"
	],
	Validate = Validate_ContractScopeRow
);

/// Canonical Container row for one ContractScopeRow.
pub type ContractScopeRowContainer = Carrier::Row<ContractScopeRowKind>;

impl ContractScopeRow {
	/// Wraps this ContractScopeRow row as one canonical Container row.
	pub fn As_Container(&self) -> ContractScopeRowContainer {
		ContractScopeRowContainer::From_Body(
			format!("DeriveEditorContractScopeRow:{}", self.Owner),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
