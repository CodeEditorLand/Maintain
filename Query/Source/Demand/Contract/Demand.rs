//! # Query::Demand::Contract::Demand: one named question

/// One named question.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractDemand {
	/// The demand family; this pilot answers `Type.Resolve`.
	pub Family: String,

	/// The upstream source name; this pilot answers `VSCode`.
	pub Source: String,

	/// The tree locator of the source file, under `src/`.
	pub Scope: String,

	/// The type name to lower.
	pub Type: String,

	/// The projection representation; this pilot answers
	/// `Project::Contract::Schema::Const`.
	pub Representation: String,

	/// Member names that must be lowered in the type.
	pub Required: Vec<String>,
}

/// Validates one ContractDemand row: Family is required.
pub fn Validate_ContractDemand(Body: &ContractDemand) -> Result<(), String> {
	if Body.Family.trim().is_empty() {
		return Err(String::from("QueryContractDemand: Family is required"));
	}

	Ok(())
}

// Canonical QueryContractDemand Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractDemandKind,
	"QueryContractDemand",
	ContractDemand,
	Columns =
		["Family", "Source", "Scope", "Type", "Representation", "Required"],
	Validate = Validate_ContractDemand
);

/// Canonical Container row for one ContractDemand.
pub type ContractDemandContainer = Carrier::Row<ContractDemandKind>;

impl ContractDemand {
	/// Wraps this ContractDemand row as one canonical Container row.
	pub fn As_Container(&self) -> ContractDemandContainer {
		ContractDemandContainer::From_Body(
			format!("QueryContractDemand:{}", self.Family),
			self.clone(),
		)
	}
}

use serde::Deserialize;
