//=============================================================================//
// File Path: Element/Maintain/Source/Function/Describe.rs
//=============================================================================//
// Module: Describe
//
// Brief Description: Render the one-line summary the `policy` verb prints.
//
// WHY THIS EXISTS:
// ================
//
// A resolved policy is a large structure, and the question a reader asks
// first is small: which pass is this, where does it look, and how much of
// the version chain is pinned. Those three answers fit on one line, so the
// verb has nothing to format and a second reader of the same policy cannot
// print a different summary.
//
// WHAT IT REFUSES:
// ================
//
// - A dump: the whole policy is not printed here; a verb that needs it
//   writes a file, not a paragraph.
// - A count without a subject: the line names what it counts.
// - A decision: the summary reports the policy, it never judges it.
//=============================================================================//

use crate::Interface::Policy::Policy;

/// Render the resolved mode, the scope roots and the chain length.
pub fn Fn(Resolved:&Policy) -> String {
	format!(
		"mode {} | roots {} | chain {}",
		Resolved.Mode,
		Resolved.Scope.Roots.join(", "),
		Resolved.Registry.Chain.len()
	)
}
