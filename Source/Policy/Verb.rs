//! # Policy::Verb: the closed set of policy operations
//!
//! ## What this is
//!
//! The two questions the `Policy` command answers: what the resolved policy
//! is, and what shape the file it was read from must have.
//!
//! ## Why it exists
//!
//! Both answers come from the same types, and both are things a maintainer
//! asks by name. Naming them as variants means the command surface is the set
//! rather than a flag per question, and the help text is the enum.
//!
//! ## What it refuses
//!
//! - A free-form name: the parser accepts only these variants.
//! - A lowercase command value: every variant states its `#[value(name)]`, so
//!   the command surface is PascalCase.
//! - Behaviour: an operation names what to answer, never how.

use clap::ValueEnum;

/// One policy operation the `Policy` command dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
	/// Print the resolved policy: mode, scope roots and chain length.
	#[value(name = "Show")]
	Show,

	/// Print the JSON Schema generated from the policy types.
	#[value(name = "Schema")]
	Schema,
}
