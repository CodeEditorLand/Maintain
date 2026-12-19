//! # Policy::Verb: the closed set of policy operations
//!
//! ## Contract
//!
//! - `Enum`: the two `Policy` command operations - `Show` prints the resolved
//!   policy, `Schema` prints the generated JSON Schema.
//! - `MUST NOT` accept a name other than `Show` or `Schema` (mechanism: clap
//!   `ValueEnum`).
//! - Refuses a free-form or lowercase command value: every variant states its
//!   `#[value(name)]` in PascalCase (mechanism: clap parser).
//!
//! ## Limits
//!
//! - Does not carry behaviour; an operation names what to answer, never how.
//! - Does not guarantee the resolved policy or schema content; the command
//!   handlers own those answers.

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
