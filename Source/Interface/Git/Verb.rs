//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Git/Verb.rs
//=============================================================================//
// Module: Verb
//
// Brief Description: The closed set of repository operations.
//
// WHY THIS EXISTS:
// ================
//
// The `repository` verb takes one operation and runs it over the whole
// tree. Spelling that operation as a variant rather than a string means
// the dispatcher cannot reach a branch that does not exist, the help text
// lists exactly what is available, and adding an operation is one variant
// plus one match arm that the compiler insists on.
//
// WHAT IT REFUSES:
// ================
//
// - A free-form name: the parser accepts only these variants, so a typo is
//   refused before any repository is opened.
// - A second list: the help text and the dispatcher read this set, so
//   there is no parallel table to fall out of step.
// - Behaviour: an operation names what to do, never how.
//=============================================================================//

use clap::ValueEnum;

/// One repository operation the `repository` verb dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Verb {
	/// Report every changed path and every submodule.
	Status,

	/// Point each repository at its tracked `.githooks`.
	Hooks,

	/// Copy each `.gitmodules` URL into the repository configuration.
	Sync,

	/// Move an embedded `.git` directory into `.git/modules`.
	Absorb,

	/// Pack loose objects and expire unreachable ones.
	Garbage,

	/// Write the commit-graph cache.
	CommitGraph,

	/// Drop remote-tracking references the remote no longer has.
	PruneRemote,
}
