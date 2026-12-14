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
//! Substitution replaces a boundary, not a body. **Which field identifies a service
//! is not a decision this crate makes**: it is a fact about the pinned source, and it
//! changes when VS Code changes. So the record carries the mechanism that resolves it
//! (`Resolution`) instead of a comment asserting one.
//!
//! That is what preserves the *how*: a derivation reads `Resolution.Mechanism` and
//! `Resolution.Key` and emits the shape this store keys on, so a VS Code release
//! re-derives the key rather than silently contradicting a doc comment.
//!
//! ## What it refuses
//!
//! - An id without a module: a service whose owner cannot be named is not
//!   addressable, and therefore not substitutable.
//! - A record without `Resolution`: a key that cannot name the mechanism resolving
//!   it is an assertion, and an assertion cannot adapt.
//! - A side of `unknown` treated as `browser`: an unknown is not a pass, and a
//!   wrong side silently produces a substitution that cannot run.

use serde::{Deserialize, Serialize};

use crate::Identity::Canonical;

/// The record schema this module writes.
///
/// A change to *which field resolves a service* is a change to this schema's major,
/// because it changes the store's key - never a quiet reinterpretation of it.
pub const SCHEMA:&str = "Land.Knowledge.Service/0";

/// How the container resolves a service: the derivation behind the key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resolution {
	/// The mechanism that registers and resolves services, e.g. `createDecorator`.
	pub Mechanism:String,

	/// The module in the pinned source that defines the mechanism.
	pub Module:String,

	/// Which field the mechanism resolves by: `Id`, `Symbol`, or another name.
	///
	/// This is the field the store is keyed on. It is data because it is a fact
	/// about the source, and the fact is what a release can change.
	pub Key:String,

	/// The syntactic form that was found, so the fact can be re-checked.
	pub Evidence:String,
}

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

	/// The derivation that decides the key: mechanism, module, field, evidence.
	pub Resolution:Resolution,

	/// What produced this record, so the record can be audited or replayed.
	pub Derivation:String,
}

impl Type {
	/// The value this record must be stored under, as the derivation defines it.
	///
	/// Reading the key from `Resolution` rather than assuming `Id` is what keeps the
	/// store honest when the mechanism changes: the key follows the fact.
	pub fn Key(&self) -> &str {
		match self.Resolution.Key.as_str() {
			"Symbol" => &self.Symbol,

			_ => &self.Id,
		}
	}
}

impl Canonical::sealed::Sealed for Type {}

impl Canonical::Value for Type {}
