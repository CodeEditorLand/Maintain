//! # Verify::Replay::Report: the result of one comparison
//!
//! ## Contract
//!
//! - `ReplayReportRow`: the result of one comparison: `Identical`, `Compared`,
//!   `Divergences` and `Truncated`.
//!
//! ## Limits
//!
//! - A plain data shape; `Fn::Fn` fills it.

/// The result of one comparison.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayReportRow {
	/// True when every relative path exists in both trees with equal
	/// bytes.
	pub Identical: bool,

	/// How many paths were compared (the union of both trees).
	pub Compared: usize,

	/// The divergences found, up to `Cap::Const`.
	pub Divergences: Vec<Divergence::ReplayDivergence>,

	/// True when more divergences exist than were recorded.
	pub Truncated: bool,
}

/// Validates one replay report: Identical implies no divergence and Truncated
/// implies recorded divergences.
pub fn Validate_Replay_Report(Body: &ReplayReportRow) -> Result<(), String> {
	if Body.Identical && !Body.Divergences.is_empty() {
		return Err(String::from(
			"verify replay report: Identical requires no Divergences",
		));
	}

	if Body.Truncated && Body.Divergences.is_empty() {
		return Err(String::from(
			"verify replay report: Truncated requires recorded Divergences",
		));
	}

	Ok(())
}

// Canonical replay-report Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ReplayReportKind,
	"VerifyReplayReport",
	ReplayReportRow,
	Columns = ["Identical", "Compared", "Divergences", "Truncated"],
	Validate = Validate_Replay_Report
);

/// Canonical Container row for one replay comparison report.
pub type ReplayReportContainer = Carrier::Row<ReplayReportKind>;

impl ReplayReportRow {
	/// Compared paths measured in Containers (1 path = 1 C).
	pub fn Compared_Count(&self) -> Carrier::ContainerCount {
		Carrier::ContainerCount::New(self.Compared as u64)
	}

	/// Wraps this report as one canonical Container row.
	pub fn As_Container(&self) -> ReplayReportContainer {
		ReplayReportContainer::From_Body(
			String::from("VerifyReplayReport"),
			self.clone(),
		)
	}
}

use super::Divergence;
