//! # Derive::IPC::Project::Operation: one channel method from source
//!
//! ## Contract
//!
//! - `Operation`: the canonical record with `Schema`, `Identity`, `Invocation`,
//!   `Parameter` (serialized as `Parameters`), `Outcome` (serialized as
//!   `Result`), `Cancellation` and `Effect`.
//! - `MUST` serialize `Parameter` as `Parameters` and `Outcome` as `Result`
//!   (mechanism: `serde` rename attributes).
//! - `MUST` keep `Identity` in `VSCode.<channel>.<method>` form; it names the
//!   semantic operation, not a source path or revision (mechanism: `Extract`'s
//!   construction and the absence of path/revision fields).
//! - Refuses an invented effect: `Effect` is `None` until a policy states one
//!   (mechanism: `Option<String>` and `Extract` setting `None`).
//! - `Operation` implements `Identity::Canonical::Value` through the sealed
//!   trait, so its declaration order is the canonical byte order.
//!
//! ## Limits
//!
//! - Does not carry the source path or revision.
//! - Does not classify effects.

/// One protocol operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectOperationRow {
	/// The record schema this value is written against.
	pub Schema: String,

	/// The semantic identity: `VSCode.<channel>.<method>`.
	pub Identity: String,

	/// How the call is invoked.
	pub Invocation: String,

	/// The parameters, in declaration order.
	#[serde(rename = "Parameters")]
	pub Parameter: Vec<Parameter>,

	/// What the call returns.
	#[serde(rename = "Result")]
	pub Outcome: Outcome,

	/// Whether the call site carries a cancellation token.
	pub Cancellation: Cancellation,

	/// A classification, when a declared policy states one.
	pub Effect: Option<String>,
}

#[path = "Operation/ImplCanonicalSealed.rs"]
pub mod ImplCanonicalSealed;

#[path = "Operation/ImplCanonicalValue.rs"]
pub mod ImplCanonicalValue;

/// Validates one ProjectOperationRow row: Schema is required.
pub fn Validate_ProjectOperationRow(
	Body: &ProjectOperationRow,
) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from(
			"DeriveProjectOperationRow: Schema is required",
		));
	}

	Ok(())
}

// Canonical DeriveProjectOperationRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProjectOperationRowKind,
	"DeriveProjectOperationRow",
	ProjectOperationRow,
	Columns = [
		"Schema",
		"Identity",
		"Invocation",
		"Parameter",
		"Outcome",
		"Cancellation",
		"Effect"
	],
	Validate = Validate_ProjectOperationRow
);

/// Canonical Container row for one ProjectOperationRow.
pub type ProjectOperationRowContainer = Carrier::Row<ProjectOperationRowKind>;

impl ProjectOperationRow {
	/// Wraps this ProjectOperationRow row as one canonical Container row.
	pub fn As_Container(&self) -> ProjectOperationRowContainer {
		ProjectOperationRowContainer::From_Body(
			format!("DeriveProjectOperationRow:{}", self.Schema),
			self.clone(),
		)
	}
}

use serde::{Deserialize, Serialize};

use crate::IPC::Project::{
	Cancellation::ProjectCancellation as Cancellation,
	Outcome::ProjectOutcomeRow as Outcome,
	Parameter::ProjectParameter as Parameter,
};
