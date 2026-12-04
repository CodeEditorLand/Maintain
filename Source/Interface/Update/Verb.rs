//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Update/Verb.rs
//=============================================================================//
// Module: Verb
//
// Brief Description: The closed set of update operations.
//
// WHY THIS EXISTS:
// ================
//
// A maintainer types one of these, and every one of them is a different
// question about the same tree: what would happen, do it, install the tree,
// write the pins, check the graph, report the tools, list the manifests.
// Naming them as variants means `--dry-run` and `--ecosystem` are honoured
// by one dispatcher instead of being re-implemented per verb, and the help
// text is the set rather than a list kept beside it.
//
// WHAT IT REFUSES:
// ================
//
// - A free-form name: the parser accepts only these variants.
// - A second list: the dispatcher matches this enum exhaustively.
// - Behaviour: an operation names what to do, never how.
//=============================================================================//

use clap::ValueEnum;

/// One update operation the `update` verb dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Verb {
	/// Print the plan and change nothing.
	Plan,

	/// Run the plan: commands first, then the writes.
	Apply,

	/// Install the tree: frozen lockfiles under `outdated`, plain otherwise.
	Install,

	/// Write only the registry pins and the range expansions.
	Pin,

	/// Run the policy's resolution check.
	Verify,

	/// Report every required tool, and install what is missing.
	Tools,

	/// List every manifest the policy lets the pass see.
	Scopes,
}
