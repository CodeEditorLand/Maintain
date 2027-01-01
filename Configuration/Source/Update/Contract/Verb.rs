//! # Update::Contract::Verb: the closed set of update operations
//!
//! ## Contract
//!
//! - `ContractVerbEnumType`: the seven `ValueEnum` operations `Plan`, `Apply`, `Install`,
//!   `Pin`, `Verify`, `Tools` and `Scopes`.
//! - `MUST` accept only these PascalCase command values (mechanism:
//!   `#[value(name = ...)]` on every variant under clap's `ValueEnum`).
//! - `MUST` be matched exhaustively by the dispatcher (mechanism: `match` in
//!   `Update::Execution::Run::Fn`).
//!
//! ## Limits
//!
//! - Names what to do only; it holds no behaviour and defines no dispatch.
//! - Does not carry the help text; clap derives that from the variant docs.

/// One update operation the `Update` command dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ContractVerbEnumType {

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

use clap::ValueEnum;
