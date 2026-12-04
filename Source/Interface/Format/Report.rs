//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Format/Report.rs
//=============================================================================//
// Module: Report
//
// Brief Description: Everything one run found and everything it did.
//
// WHY THIS EXISTS:
// ================
//
// `--dry-run` exists so the list can be read without being worked through,
// and that only holds if the printed list is the list the run would use.
// Holding the targets and the outcomes in one value means the dry run and
// the real run print through the same renderer, and it means a count is
// always printed beside the list it counts rather than in place of it.
//
// The two fields answer two different questions and neither is derived from
// the other: a dry run has targets and no outcomes, and a real run has an
// outcome for every target the native passes read. The external programs
// report an exit code, not a file list, so their work is not claimed here.
//
// WHAT IT REFUSES:
// ================
//
// - A summary string: the renderer derives every line from the two lists,
//   so a summary cannot drift from them.
// - A total: counting is the renderer's business, because a total without
//   the rows it counts hides the work.
// - Behaviour: this file states the shape of a run, never the run.
//=============================================================================//

use crate::Interface::Format::{Outcome::Outcome, Target::Target};

/// Everything one run found and everything it did.
#[derive(Debug, Clone)]
pub struct Report {
	/// Every file and pass the walk found, sorted by path.
	pub Targets:Vec<Target>,

	/// What every native pass did, in the order it ran.
	pub Outcomes:Vec<Outcome>,
}
