//! # Codegen::Run: the `Codegen` verb, one generator over the tree
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Operation:Verb::Enum, DryRun:bool) -> Type<bool>`:
//!   dispatch one codegen operation to its generator and return whether any
//!   artefact changed.
//! - `MUST` cover every `Verb::Enum` variant (mechanism: exhaustive `match`).
//! - `MUST` forward `DryRun` to every generator that takes it; `Reconcile`
//!   takes no flag (mechanism: per-arm call).
//! - Refuses a missing arm at compile time (mechanism: exhaustive `match`).
//!
//! ## Limits
//!
//! - Does not resolve the Land root; the caller resolves it.
//! - Does not enforce `DryRun` itself; each generator arm decides with it.
//! - Does not spawn programs; the generator modules reach `Runtime::Command`.
//!
//! Because: one dispatch keeps the root and the write decision in one place
//! and makes a new generator an arm the compiler insists on.

use std::path::Path;

use crate::Runtime::Error::Result::Type;
use super::{
	Contract,
	DTO,
	Identity,
	Product,
	Reconcile,
	Reverse,
	Services,
	SwallowRules,
	Sync,
	Tier,
	Transport,
	Verb,
};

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
/// write its artefact.
pub fn Fn(LandRoot:&Path, Operation:Verb::Enum, DryRun:bool) -> Type<bool> {
	match Operation {
		Verb::Enum::Product => {
			Product::Merge::Fn(LandRoot, DryRun).map(|Each| Each.Changed)
		},

		Verb::Enum::Identity => Identity::Fn(LandRoot, DryRun),

		Verb::Enum::Sync => Sync::Run::Fn(LandRoot, DryRun),

		Verb::Enum::Contract => Contract::Fn(LandRoot, DryRun),

		Verb::Enum::Reconcile => Reconcile::Fn(LandRoot),

		Verb::Enum::Tier => Tier::Fn(LandRoot, DryRun),

		Verb::Enum::SwallowRules => SwallowRules::Fn(LandRoot, DryRun),

		Verb::Enum::Reverse => Reverse::Fn(LandRoot, DryRun),

		Verb::Enum::Services => Services::Fn(LandRoot, DryRun),

		Verb::Enum::Transport => Transport::Fn(LandRoot, DryRun),

		Verb::Enum::DTO => DTO::Fn(LandRoot, DryRun),
	}
}
