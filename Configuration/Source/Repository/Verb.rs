//! # Repository::Verb: the closed set of repository operations
//!
//! ## What this is
//!
//! The operations the `Repository` command dispatches, one variant per
//! operation.
//!
//! ## Why it exists
//!
//! The `Repository` command takes one operation and runs it over the whole
//! tree. Spelling that operation as a variant rather than a string means
//! the dispatcher cannot reach a branch that does not exist, the help text
//! lists exactly what is available, and adding an operation is one variant
//! plus one match arm that the compiler insists on.
//!
//! ## What it refuses
//!
//! - A free-form name: the parser accepts only these variants, so a typo is
//!   refused before any repository is opened.
//! - A second list: the help text and the dispatcher read this set, so there is
//!   no parallel table to fall out of step.
//! - A lowercase command value: every variant states its `#[value(name)]`, so
//!   the command surface is PascalCase like the rest of `Maintain`.
//! - Behaviour: an operation names what to do, never how.

use clap::ValueEnum;

/// One repository operation the `Repository` command dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
	/// Report every changed path and every submodule.
	#[value(name = "Status")]
	Status,

	/// Point each repository at its tracked `.githooks`.
	#[value(name = "Hooks")]
	Hooks,

	/// Clone and check out every declared submodule, recursively.
	#[value(name = "Init")]
	Init,

	/// Rewrite every `.gitmodules` of the tree in one canonical shape.
	#[value(name = "Modules")]
	Modules,

	/// Rename every `license.txt` and `license.md` to `LICENSE`.
	#[value(name = "License")]
	License,

	/// Move every mirror onto its `Parent` tip and publish it.
	#[value(name = "Reset")]
	Reset,

	/// Cache each remote's owner and name in git config.
	#[value(name = "Identity")]
	Identity,

	/// Apply the GitHub settings every fork of ours carries.
	#[value(name = "Setting")]
	Setting,

	/// Merge each repository's `Parent` branch into its current one.
	#[value(name = "Merge")]
	Merge,

	/// Bring every `Integration` up to its `Current`.
	#[value(name = "Rebase")]
	Rebase,

	/// Rewrite the moved submodule gitlinks this repository records.
	#[value(name = "Pin")]
	Pin,

	/// Point every repository's default branch at one name.
	#[value(name = "Default")]
	Default,

	/// Rewrite every repository's GitHub name into the house spelling.
	#[value(name = "Rename")]
	Rename,

	/// Copy each `.gitmodules` URL into the repository configuration.
	#[value(name = "Sync")]
	Sync,

	/// Resolve every fork remote into the canonical `Source`.
	#[value(name = "Configure")]
	Configure,

	/// Rewrite every GitHub HTTPS remote onto the `ssh://` transport.
	#[value(name = "Transport")]
	Transport,

	/// Rename every `origin` remote to `Source`.
	#[value(name = "Origin")]
	Origin,

	/// Pin, commit, push and sync every repository, deepest first.
	#[value(name = "Advance")]
	Advance,

	/// Put every repository on one branch, creating it when absent.
	#[value(name = "Branch")]
	Branch,

	/// Move an embedded `.git` directory into `.git/modules`.
	#[value(name = "Absorb")]
	Absorb,

	/// Pack loose objects and expire unreachable ones.
	#[value(name = "Garbage")]
	Garbage,

	/// Write the commit-graph cache.
	#[value(name = "CommitGraph")]
	CommitGraph,

	/// Drop remote-tracking references the remote no longer has.
	#[value(name = "PruneRemote")]
	PruneRemote,

	/// Commit every staged path, then push and pull every repository.
	#[value(name = "Save")]
	Save,
}
