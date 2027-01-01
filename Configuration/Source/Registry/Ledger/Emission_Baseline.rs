//! # Registry::Ledger::Emission_Baseline: one emission baseline count in the generation-ledger view
//!
//! ## Contract
//!
//! - `Struct`: one committed per-source/per-pattern manual-emission baseline
//!   count of the `Land.Generation/1` ledger.
//!
//! ## Limits
//!
//! - A view row only; `Registry::Emission_Baselines()` owns the source table.

/// One emission baseline row of the generation-ledger view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LedgerEmissionBaselineRow {

	/// Registered generator, artifact or renderer source path.
	pub Source:String,

	/// Pattern whose manual-emission sites are baselined.
	pub Pattern:String,

	/// Exact current count of flagged sites for this source and pattern.
	pub Count:usize,
}

/// Validates one emission-baseline row: Source and Pattern are required and
/// Count must be positive.
pub fn Validate_Emission_Baseline(Body:&LedgerEmissionBaselineRow) -> Result<(), String> {

	if Body.Source.trim().is_empty()

		|| Body.Pattern.trim().is_empty()

		|| Body.Count == 0
	{
		return Err(String::from(
			"ledger emission baseline: Source and Pattern are required and Count must be positive",
		));
	}

	Ok(())
}

// Canonical ledger-emission-baseline Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	LedgerEmissionBaselineKind,

	"LedgerEmissionBaseline",

	LedgerEmissionBaselineRow,

	Columns = [
		"Source",

		"Pattern",

		"Count",
	],

	Validate = Validate_Emission_Baseline
);

/// Canonical Container row for one emission baseline row.
pub type EmissionBaselineRow = Common::Notice::Row<LedgerEmissionBaselineKind>;

impl LedgerEmissionBaselineRow {

	/// Wraps this baseline body as one canonical Container row.
	pub fn As_Container(&self) -> EmissionBaselineRow {
		EmissionBaselineRow::From_Body(
			format!("EmissionBaseline/{}:{}", self.Source, self.Pattern),

			self.clone(),
		)
	}
}
