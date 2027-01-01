//! # Registry::Ledger::Finding: one report-mode overlap finding in the generation-ledger view
//!
//! ## Contract
//!
//! - `LedgerFindingRow`: one report-mode overlap finding of the `Land.Generation/1`
//!   ledger.
//!
//! ## Limits
//!
//! - A view row only; `Registry::Findings()` owns the source table.

/// One report-mode overlap finding of the generation-ledger view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LedgerFindingRow {

	/// Stable finding id.
	pub ID:String,

	/// Finding mode; only `Report` is accepted.
	pub Mode:String,

	/// The finding detail.
	pub Detail:String,

	/// The generator ids that write the overlapping trees.
	pub Writers:Vec<String>,
}

/// Validates one report-mode overlap finding row: ID, Report mode and Detail are required.
pub fn Validate_Finding(Body:&LedgerFindingRow) -> Result<(), String> {

	if Body.ID.trim().is_empty()

		|| Body.Mode != "Report"
		|| Body.Detail.trim().is_empty()

	{
		return Err(format!(
			"ledger finding `{}`: ID, Detail and Mode=Report are required",

			Body.ID
		));
	}

	Ok(())
}

// Canonical ledger-finding Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	LedgerFindingKind,

	"LedgerFinding",

	LedgerFindingRow,

	Columns = ["ID", "Mode", "Detail", "Writers"],

	Validate = Validate_Finding
);

/// Canonical Container row for one report-mode overlap finding.
pub type FindingRow = Common::Notice::Row<LedgerFindingKind>;

impl LedgerFindingRow {

	/// Wraps this finding body as one canonical Container row.
	pub fn As_Container(&self) -> FindingRow {
		FindingRow::From_Body(format!("Finding/{}", self.ID), self.clone())
	}
}
