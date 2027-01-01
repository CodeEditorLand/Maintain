//! # Query::Demand::Contract::Reply: one answered question

/// One answered question.
#[derive(Debug, Clone, Serialize)]
pub struct ContractReply {
	/// The reply schema identifier, `Land.Development.QueryReply/0`.
	pub Schema: &'static str,

	/// The reply status, `Candidate` for a lowering.
	pub Status: &'static str,

	/// The Element named by the Require document.
	pub Element: String,

	/// The name of the demand being answered.
	pub Demand: String,

	/// The pinned upstream commit ID, lowercased.
	pub Revision: String,

	/// The lowered behavioral projection.
	pub Projection: Projection,
}

/// Validates one ContractReply row: Schema is required.
pub fn Validate_ContractReply(Body: &ContractReply) -> Result<(), String> {
	if Body.Schema.trim().is_empty() {
		return Err(String::from("QueryContractReply: Schema is required"));
	}

	Ok(())
}

// Canonical QueryContractReply Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractReplyKind,
	"QueryContractReply",
	ContractReply,
	Columns =
		["Schema", "Status", "Element", "Demand", "Revision", "Projection"],
	Validate = Validate_ContractReply
);

/// Canonical Container row for one ContractReply.
pub type ContractReplyContainer = Carrier::Row<ContractReplyKind>;

impl ContractReply {
	/// Wraps this ContractReply row as one canonical Container row.
	pub fn As_Container(&self) -> ContractReplyContainer {
		ContractReplyContainer::From_Body(
			format!("QueryContractReply:{}", self.Schema),
			self.clone(),
		)
	}
}

use serde::Serialize;
use ::DeriveEditor::Editor::Project::Contract::Projection::ContractProjection as Projection;
