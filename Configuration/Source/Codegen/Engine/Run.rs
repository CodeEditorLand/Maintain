//! # Codegen::Engine::Run: the `Codegen` verb, one generator over the tree
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Operation:Verb::Enum, DryRun:bool) -> Type<bool>`:
//!   dispatch one codegen operation to the `Run` pointer of its
//!   `Registry::Codegen_Verbs` row and return whether any artefact changed.
//! - `MUST` cover every `Verb::Enum` variant (mechanism: `Registry::Validate()`
//!   reports `UnregisteredCodegenVariant` and `Test/Derivation/Registration.rs`
//!   fails when the enum and registry sets differ).
//! - `MUST` forward `DryRun` to every generator that takes it; `Reconcile`
//!   takes no flag (mechanism: the per-row `Run_Product`/… wrappers in
//!   `Registry.rs`).
//! - Refuses an operation with no registry row as `Enum::Refused`.
//!
//! ## Limits
//!
//! - Does not resolve the Land root; the caller resolves it.
//! - Does not enforce `DryRun` itself; each registry row's dispatch wrapper
//!   decides with it.
//! - Does not spawn programs; the generator modules reach `Runtime::Command`.
//!
//! Because: the registry row owns the spelling, help text, build order,
//! ledger id and dispatch target, so a new generator cannot be parsed and
//! silently ignored or dispatched to a different owner than the ledger names.

/// Run one code-generation operation over the tree.
///
/// Returns whether any artefact would have changed, as a **value**. `--Check`
/// is the caller that reads it; a plain run ignores it. The answer must not be
/// a process-global: two generators in one process would reset each other's
/// flag.
///
/// # Errors
///
/// Returns the selected generator's error when it cannot read, render or
/// write its artefact, or `Enum::Refused` when the operation has no
/// `Registry::Codegen_Verbs` row.
pub fn Fn(LandRoot:&Path, Operation:Verb::Enum, DryRun:bool) -> Type<bool> {

	match crate::Registry::Find_Codegen(Operation) {
		Some(Row) => (Row.Run)(LandRoot, DryRun),

		None => {
			Err(Enum::Refused(format!(
				"codegen operation `{Operation:?}` is not registered in \
			 Registry::Codegen_Verbs"
			)))
		},
	}
}

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

use super::Verb;
