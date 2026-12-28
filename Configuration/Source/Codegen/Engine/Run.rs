//! # Codegen::Engine::Run: the `Codegen` verb, one generator over the tree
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
			Product::Merge::Fn::Fn(LandRoot, DryRun).map(|Each| Each.Changed)
		},

		Verb::Enum::Identity => Identity::Fn::Fn(LandRoot, DryRun),

		Verb::Enum::Sync => Sync::Run::Fn::Fn(LandRoot, DryRun),

		Verb::Enum::Contract => Contract::Fn::Fn(LandRoot, DryRun),

		Verb::Enum::Reconcile => Reconcile::Fn(LandRoot),

		Verb::Enum::Tier => Tier::Fn::Fn(LandRoot, DryRun),

		Verb::Enum::SwallowRules => SwallowRules::Fn::Fn(LandRoot, DryRun),

		Verb::Enum::Reverse => Reverse::Fn::Fn(LandRoot, DryRun),

		Verb::Enum::MainThreadProtocol => {
			MainThreadProtocol::Fn::Fn(LandRoot, DryRun)
		},

		Verb::Enum::Services => Services::Run::Fn(LandRoot, DryRun),

		Verb::Enum::Transport => Transport::Fn::Fn(LandRoot, DryRun),

		Verb::Enum::DTO => DTO::Fn::Fn(LandRoot, DryRun),

		Verb::Enum::Profiles => {
			Template::Profiles::Project::Fn(LandRoot, DryRun)
				.map_err(Enum::Refused)
		},
	}
}

use std::path::Path;

use crate::{
	Codegen::{
		Generator::{
			DTO,
			Identity,
			MainThreadProtocol,
			Reverse,
			Services,
			SwallowRules,
		},
		Output::{Tier, Transport},
		Product,
		Sync,
	},
	Runtime::Error::{Enum, Result::Type},
	Template,
};
use super::{Contract, Reconcile, Verb};
