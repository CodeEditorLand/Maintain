//! # Query::Demand::Contract::Request: one Element's stored construction questions

/// One Element's stored construction questions.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContractRequestRow {
	/// The Require document version; only `1` is accepted.
	pub Version: u32,

	/// The Element that owns the stored questions.
	pub Element: String,

	/// Named demands, keyed by demand name.
	pub Query: BBTreeMap<String, Demand>,
}

/// Validates one ContractRequestRow row: Element is required.
pub fn Validate_ContractRequestRow(
	Body: &ContractRequestRow,
) -> Result<(), String> {
	if Body.Element.trim().is_empty() {
		return Err(String::from(
			"QueryContractRequestRow: Element is required",
		));
	}

	Ok(())
}

// Canonical QueryContractRequestRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ContractRequestRowKind,
	"QueryContractRequestRow",
	ContractRequestRow,
	Columns = ["Version", "Element", "Query"],
	Validate = Validate_ContractRequestRow
);

/// Canonical Container row for one ContractRequestRow.
pub type ContractRequestRowContainer = Carrier::Row<ContractRequestRowKind>;

impl ContractRequestRow {
	/// Wraps this ContractRequestRow row as one canonical Container row.
	pub fn As_Container(&self) -> ContractRequestRowContainer {
		ContractRequestRowContainer::From_Body(
			format!("QueryContractRequestRow:{}", self.Element),
			self.clone(),
		)
	}
}

use bbtree::unsync::BBTreeMap;
use serde::Deserialize;

use super::Demand::ContractDemand as Demand;
