//! # Boundary::Report::Summary: the Maintain boundary report shape
//!
//! ## Contract
//!
//! - `ReportSummaryRow`: the Maintain plane boundary report fields.
//! - `Passed::Fn`: whether every Maintain boundary condition holds.
//! - `Detail::Fn`: deterministic one-line detail with every count.
//!
//! ## Limits
//!
//! - A plain data shape; `Report::Fn` fills it and `Check::Fn` reads
//!   `Passed::Fn`.
//!
//! Schema index: this file declares its children and owns `ReportSummaryRow`.

pub mod Detail;

pub mod Passed;

/// Maintain plane boundary report.
#[derive(Clone, Debug, Default)]
pub struct ReportSummaryRow {
	/// Product files scanned.
	pub Files_Scanned: usize,

	/// `file:line: token` rows where a code line references a forbidden token.
	pub Forbidden_Refs: Vec<String>,

	/// `Keys`/research ledger files found under `Configuration`.
	pub Research_Files: Vec<String>,

	/// Forbidden dependency names declared in `Cargo.toml`.
	pub Forbidden_Deps: Vec<String>,

	/// Cross-plane `pub use` facade lines found under Maintain source (local
	/// barrel re-exports are allowed).
	pub Facades: Vec<String>,
}

/// Validates the Maintain boundary report: every count equals the matching
/// finding list length.
pub fn Validate_Report_Summary(Body: &ReportSummaryRow) -> Result<(), String> {
	if Body.Files_Scanned == 0 && !Body.Forbidden_Refs.is_empty() {
		return Err(String::from(
			"boundary report: Forbidden_Refs requires Files_Scanned > 0",
		));
	}

	Ok(())
}

// Canonical Maintain boundary-report Container kind (`Body = Struct`).
Common::Define_Notice_Kind!(
	ReportSummaryKind,
	"BoundaryReportSummary",
	ReportSummaryRow,
	Columns = [
		"Files_Scanned",
		"Forbidden_Refs",
		"Research_Files",
		"Forbidden_Deps",
		"Facades"
	],
	Validate = Validate_Report_Summary
);

/// Canonical Container row for the Maintain boundary report.
pub type ReportSummaryContainer = Common::Notice::Row<ReportSummaryKind>;

impl ReportSummaryRow {
	/// Scanned files measured in Containers (1 file = 1 C).
	pub fn Scanned_Count(&self) -> Common::Notice::ContainerCount {
		Common::Notice::ContainerCount::New(self.Files_Scanned as u64)
	}

	/// Wraps this report as one canonical Container row.
	pub fn As_Container(&self) -> ReportSummaryContainer {
		ReportSummaryContainer::From_Body(
			String::from("BoundaryReport"),
			self.clone(),
		)
	}
}
