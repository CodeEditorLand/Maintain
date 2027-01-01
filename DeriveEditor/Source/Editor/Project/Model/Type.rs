//! # DeriveEditor::Editor::Project::Model::Type: One type the consumer will emit.
//!
//! ## Contract
//!
//! - `ProjectModelRow`: One type the consumer will emit.
//!
//! ## Limits
//!
//! - One leaf of `DeriveEditor::Editor::Project::Model`; the parent module owns
//!   the shared contract.

/// One type the consumer will emit.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct ProjectModelRow {
	/// The type name.
	pub Name: String,

	/// Where the declaration sits in its source.
	pub Span: Span,

	/// The upstream superclass, when the class declares one.
	///
	/// A subclass's state is flattened into `Field` and inherited instance
	/// operations are emitted as `Delegate` forwarders; this field records
	/// the base name.
	#[serde(default)]
	pub Extends: Option<String>,

	/// The owned fields, in source order.
	pub Field: Vec<Field>,

	/// Every member of the upstream class, lowered or refused.
	pub Operation: Vec<Operation>,

	/// Four digests over this projection, so a consumer can tell which kind
	/// of change invalidated it.
	#[serde(default)]
	pub Fingerprint: Fingerprint,

	/// The variants, when the declaration is an enum rather than a class.
	///
	/// A type with variants has no fields, and a type with fields has no
	/// variants: the two lists are the discriminator, so there is no separate
	/// kind to keep in step with the declaration it came from.
	#[serde(default)]
	pub Variant: Vec<Variant>,

	/// The service, when the declaration is a `createDecorator` binding rather
	/// than a type.
	///
	/// A service is an identity, not a shape:
	/// `createDecorator<ICommandService>` names the contract, and the string
	/// is the key the dependency graph looks up. Emitting it as a struct would
	/// lose the identity; emitting it as nothing would lose the contract.
	#[serde(default)]
	pub Service: Option<Service>,
}

/// Validates one ProjectModelRow row: Name is required.
pub fn Validate_ProjectModelRow(Body: &ProjectModelRow) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from(
			"DeriveEditorProjectModelRow: Name is required",
		));
	}

	Ok(())
}

// Canonical DeriveEditorProjectModelRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectModelRowKind,
	"DeriveEditorProjectModelRow",
	ProjectModelRow,
	Columns = [
		"Name",
		"Span",
		"Extends",
		"Field",
		"Operation",
		"Fingerprint",
		"Variant",
		"Service"
	],
	Validate = Validate_ProjectModelRow
);

/// Canonical Container row for one ProjectModelRow.
pub type ProjectModelRowContainer = Carrier::Row<ProjectModelRowKind>;

impl ProjectModelRow {
	/// Wraps this ProjectModelRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectModelRowContainer {
		ProjectModelRowContainer::From_Body(
			format!("DeriveEditorProjectModelRow:{}", self.Name),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::Editor::Project::{
	Contract::{
		Fingerprint::ContractFingerprint as Fingerprint,
		Span::ContractSpan as Span,
	},
	Model::{
		Field::ModelField as Field,
		Operation::ModelOperationRow as Operation,
		Service::ModelService as Service,
		Variant::ModelVariant as Variant,
	},
};
