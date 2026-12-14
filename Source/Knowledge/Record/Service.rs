//! # Knowledge::Record::Service: one service id in the editor's container
//!
//! ## What this is
//!
//! The knowledge record for one substitutable service: the decorator id the
//! container resolves, the symbol that declares it, the module that owns it, the
//! side it runs on, and how many modules reference it.
//!
//! ## Why it exists
//!
//! Substitution replaces a boundary, not a body. VS Code resolves services by
//! decorator id, so a Rust implementation can take over a service without any
//! module being rewritten - and the ranking that decides *which* service to take
//! over first is `side = node` and *fewest dependents*. Both are facts about the
//! tree, so they belong in the store rather than in a plan document.
//!
//! ## What it refuses
//!
//! - An id without a module: a service whose owner cannot be named is not
//!   addressable, and therefore not substitutable.
//! - A side of `unknown` treated as `browser`: an unknown is not a pass, and a
//!   wrong side silently produces a substitution that cannot run.

use serde::{Deserialize, Serialize};

use crate::Identity::Canonical;

/// The record schema this module writes.
pub const SCHEMA:&str = "Land.Knowledge.Service/0";

/// One substitutable service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {
	/// The decorator id the container resolves, e.g. `terminalService`.
	pub Id:String,

	/// The symbol that declares it, e.g. `ITerminalService`.
	pub Symbol:String,

	/// The tree-relative module that declares it.
	pub Module:String,

	/// Where it runs: `node`, `browser`, `both`, or `unknown`.
	pub Side:String,

	/// How many modules reference the symbol, which is the substitution cost.
	pub Dependents:usize,

	/// What produced this record, so the record can be audited or replayed.
	pub Derivation:String,
}

impl Canonical::sealed::Sealed for Type {}

impl Canonical::Value for Type {}
