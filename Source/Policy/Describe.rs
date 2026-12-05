
//! # Policy::Describe: the one-line summary of a resolved policy
//!
//! ## What this is
//!
//! Renders the mode, the scope roots and the chain length as one line.
//!
//! ## Why it exists
//!
//! A resolved policy is a large structure, and the question a reader asks
//! first is small. Those three answers fit on one line, so the verb has
//! nothing to format and a second reader cannot print a different summary.
//!
//! ## What it refuses
//!
//! - A dump: the whole policy is not printed here; a verb that needs it
//!   writes a file, not a paragraph.
//! - A count without a subject: the line names what it counts.
//! - A decision: the summary reports the policy, it never judges it.

use crate::Policy::Struct;

/// Render the resolved mode, the scope roots and the chain length.
pub fn Fn(Resolved:&Struct) -> String {
	format!(
		"mode {} | roots {} | chain {}",
		Resolved.Mode,
		Resolved.Scope.Roots.join(", "),
		Resolved.Registry.Chain.len()
	)
}
