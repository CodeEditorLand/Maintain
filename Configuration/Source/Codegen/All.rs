//! # Codegen::All: every generator over the tree, in one pass
//!
//! ## Contract
//!
//! - `Operations`: the ordered list of `(name, operation)` pairs every
//!   generator pass runs: `Product`, `Identity`, `Sync`, `Contract`, `Tier`,
//!   `SwallowRules`, `Reverse`, `Services`, `Transport` and `DTO`.
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<Vec<&'static str>>`: run each
//!   operation in order, return the names that changed, and propagate the first
//!   failure naming its operation.
//! - `MUST` keep the list in one place; `Build::Derive` and
//!   `Gate::Codegen_Check` both call this (mechanism: one `Operations` const).
//! - `MUST NOT` include `Reconcile`: it compares a Plan with an Export and
//!   generates nothing (mechanism: the const omits it).
//!
//! ## Limits
//!
//! - Does not decide when to run: the build calls it before a real build, the
//!   gate calls it with `DryRun` to compare (mechanism: the flag is the
//!   caller's).
//! - Does not report artefact paths; each generator prints its own `Show`
//!   lines.
//!
//! Because: the build derives every mirror and the gate checks the same set,
//! so the two can never drift into different generator lists.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};
use super::Verb;

/// Every generator pass, in the order the build runs them.
pub const Operations:&[(&str, Verb::Enum)] = &[
	("Product", Verb::Enum::Product),
	("Identity", Verb::Enum::Identity),
	("Sync", Verb::Enum::Sync),
	("Contract", Verb::Enum::Contract),
	("Tier", Verb::Enum::Tier),
	("SwallowRules", Verb::Enum::SwallowRules),
	("Reverse", Verb::Enum::Reverse),
	("Services", Verb::Enum::Services),
	("Transport", Verb::Enum::Transport),
	("DTO", Verb::Enum::DTO),
];

/// Run every generator and return the names that changed.
///
/// # Errors
///
/// Returns `Enum::Refused` naming the operation when one generator fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<Vec<&'static str>> {
	let mut Changed:Vec<&'static str> = Vec::new();

	for (Name, Operation) in Operations {
		if super::Run::Fn(LandRoot, *Operation, DryRun)
			.map_err(|Each| Enum::Refused(format!("{Name}: {Each}")))?
		{
			Changed.push(*Name);
		}
	}

	Ok(Changed)
}
