//! # Registry::Ledger::Emission_Exemption: one typed emission exemption in the generation-ledger view
//!
//! ## Contract
//!
//! - `Struct`: one typed exemption row of the `Land.Generation/1` ledger for a
//!   registered source and emission pattern.
//!
//! ## Limits
//!
//! - A view row only; `Registry::Emission_Exemptions()` owns the source table.

/// One typed emission exemption of the generation-ledger view.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LedgerEmissionExemptionRow {

	/// Registered generator, artifact or renderer source path.
	pub Source:String,

	/// The emission pattern the exemption covers (`Fmt`, `PushStr`, `Replace`,
	/// `Find`, `Write` or `Template`).
	pub Pattern:String,

	/// Why the occurrence is legitimate (`RefusalText`, `Path`, `RowLookup`,
	/// `Report`, `Config`, `Doc`, `Test`, `ShellTemplate` or `PrinterInternals`).
	pub Kind:String,

	/// Human-readable reason tied to the occurrence kind.
	pub Reason:String,

	/// Owning owner name.
	pub Owner:String,

	/// Sharing task that owns the exemption until it is removed.
	pub Task:String,
}

/// Validates one emission-exemption row: Source, Pattern, Kind, Reason, Owner
/// and Task are required.
pub fn Validate_Emission_Exemption(Body:&LedgerEmissionExemptionRow) -> Result<(), String> {

	if Body.Source.trim().is_empty()

		|| Body.Pattern.trim().is_empty()

		|| Body.Kind.trim().is_empty()

		|| Body.Reason.trim().is_empty()

		|| Body.Owner.trim().is_empty()

		|| Body.Task.trim().is_empty()

	{
		return Err(String::from(
			"ledger emission exemption: Source, Pattern, Kind, Reason, Owner and Task are required",
		));
	}

	Ok(())
}

// Canonical ledger-emission-exemption Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	LedgerEmissionExemptionKind,

	"LedgerEmissionExemption",

	LedgerEmissionExemptionRow,

	Columns = [
		"Source",

		"Pattern",

		"Kind",

		"Reason",

		"Owner",

		"Task",
	],

	Validate = Validate_Emission_Exemption
);

/// Canonical Container row for one emission exemption.
pub type EmissionExemptionRow = Common::Notice::Row<LedgerEmissionExemptionKind>;

impl LedgerEmissionExemptionRow {

	/// Wraps this exemption body as one canonical Container row.
	pub fn As_Container(&self) -> EmissionExemptionRow {
		EmissionExemptionRow::From_Body(
			format!("EmissionExemption/{}:{}", self.Source, self.Pattern),

			self.clone(),
		)
	}
}
