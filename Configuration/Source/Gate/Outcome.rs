//! # Gate::Outcome: One named gate result.
//!
//! ## Contract
//!
//! - `GateOutcomeRow`: One named gate result.
//!
//! ## Limits
//!
//! - One leaf of `Gate`; the parent module owns the shared contract.

pub mod New;

/// One named gate result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GateOutcomeRow {
	/// The check name.
	pub Name: String,

	/// Whether the check passed.
	pub Passed: bool,

	/// A short detail line.
	pub Detail: String,
}

/// Validates one gate outcome row: the check name must not be empty.
pub fn Validate_Outcome(Body: &GateOutcomeRow) -> Result<(), String> {
	if Body.Name.trim().is_empty() {
		return Err(String::from("gate-outcome: name must not be empty"));
	}

	Ok(())
}

// Canonical GateOutcome Container kind (`Body = Outcome::Struct`).
Common::Define_Notice_Kind!(
	GateOutcomeKind,
	"GateOutcome",
	GateOutcomeRow,
	Validate_Outcome
);

/// Canonical GateOutcome Container row: one named gate result as
/// `Container<GateOutcomeKind>`.
pub type GateOutcome = Common::Notice::Row<GateOutcomeKind>;

impl GateOutcomeRow {
	/// Wraps this outcome body as the canonical `GateOutcome` Container row.
	pub fn As_Container(&self, ID: &str) -> GateOutcome {
		GateOutcome::From_Body(ID.to_string(), self.clone())
	}
}
