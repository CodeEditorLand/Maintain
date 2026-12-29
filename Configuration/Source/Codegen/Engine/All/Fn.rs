//! # Codegen::Engine::All::Fn: run every generator in order
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<Vec<&'static str>>`: run each
//!   operation in order, return the names that changed, and propagate the first
//!   failure naming its operation.
//! - `MUST` keep the list in one place; `Build::Driver::Derive::Fn` and
//!   `Gate::Check::Surface::Codegen_Check::Fn` both call this (mechanism: one
//!   `Operations` const).
//!
//! ## Limits
//!
//! - Does not decide when to run: the build calls it before a real build, the
//!   gate calls it with `DryRun` to compare (mechanism: the flag is the
//!   caller's).
//! - Does not report artefact paths; each generator prints its own `Show`
//!   lines.

/// Run every generator and return the names that changed.
///
/// # Errors
///
/// Returns `Enum::Refused` naming the operation when one generator fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<Vec<&'static str>> {
	let mut Changed:Vec<&'static str> = Vec::new();

	for (Name, Operation) in super::Operations::Const {
		if super::super::Run::Fn(LandRoot, *Operation, DryRun)
			.map_err(|Each| Enum::Refused(format!("{Name}: {Each}")))?
		{
			Changed.push(*Name);
		}
	}

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
