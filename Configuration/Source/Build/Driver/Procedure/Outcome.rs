//! # Build::Driver::Procedure::Outcome: What one hook produced: the step's digest, command, gate and receipt id.

/// What one hook produced: the step's digest, command, gate and receipt id.
pub struct ProcedureOutcomeRow {
	/// The digest of what the hook produced.
	pub Digest: String,

	/// The command that produced it.
	pub Command: String,

	/// The gate that judged it.
	pub Gate: String,

	/// The receipt id, empty until settle.
	pub Receipt: String,
}

use self::ProcedureOutcomeRow as Outcome;
