//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Plan/Outcome.rs
//=============================================================================//
// Module: Outcome
//
// Brief Description: The record of carrying one plan out.
//
// WHY THIS EXISTS:
// ================
//
// Applying a plan is a sequence with one rule: the first command that
// fails stops the run, because a half-applied update is worse than a
// refused one. The caller still has to be told what happened, and it has
// to be told in the plan's own terms - which commands ran, which versions
// were written, which writes were skipped and why, and which command
// failed. Keeping those four answers together means the report is one
// value instead of four prints that can disagree.
//
// WHAT IT REFUSES:
// ================
//
// - An error for a non-zero exit: the code is a fact to report, so the
//   run ends with a name in `Failed`, not with a lost report.
// - A silent skip: a write that could not land is named with its reason.
// - A count without its names: every list holds the lines themselves.
//=============================================================================//

/// What one apply run ran, wrote, skipped and failed on.
#[derive(Debug, Clone)]
pub struct Outcome {
	/// The commands that finished successfully, in the order they ran.
	pub Ran:Vec<String>,

	/// The writes that changed a file, named by file and version.
	pub Written:Vec<String>,

	/// The writes that could not land, and why.
	pub Skipped:Vec<String>,

	/// The command that stopped the run, or none when every one succeeded.
	pub Failed:Option<String>,
}
