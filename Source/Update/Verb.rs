
//! # Update::Verb: the closed set of update operations
//!
//! ## What this is
//!
//! The seven operations the `Update` command dispatches: plan, apply,
//! install, pin, verify, tools and scopes.
//!
//! ## Why it exists
//!
//! A maintainer types one of these, and every one of them is a different
//! question about the same tree: what would happen, do it, install the
//! tree, write the pins, check the graph, report the tools, list the
//! manifests. Naming them as variants means `--DryRun` and `--Ecosystem`
//! are honoured by one dispatcher instead of being re-implemented per
//! verb, and the help text is the set rather than a list kept beside it.
//!
//! ## What it refuses
//!
//! - A free-form name: the parser accepts only these variants.
//! - A second list: the dispatcher matches this enum exhaustively.
//! - A lowercase command value: every variant states its
//!   `#[value(name)]`, so the command surface is PascalCase.
//! - Behaviour: an operation names what to do, never how.

use clap::ValueEnum;

/// One update operation the `Update` command dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
	/// Print the plan and change nothing.
	#[value(name = "Plan")]
	Plan,

	/// Run the plan: commands first, then the writes.
	#[value(name = "Apply")]
	Apply,

	/// Install the tree: frozen lockfiles under `outdated`, plain otherwise.
	#[value(name = "Install")]
	Install,

	/// Write only the registry pins and the range expansions.
	#[value(name = "Pin")]
	Pin,

	/// Run the policy's resolution check.
	#[value(name = "Verify")]
	Verify,

	/// Report every required tool, and install what is missing.
	#[value(name = "Tools")]
	Tools,

	/// List every manifest the policy lets the pass see.
	#[value(name = "Scopes")]
	Scopes,
}
