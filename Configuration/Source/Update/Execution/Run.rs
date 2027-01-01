//! # Update::Execution::Run: the `Update` verb, one intent over the whole tree
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Resolved, Operation, Ecosystem, DryRun, Install) ->
//!   Type<()>`: dispatch one `Verb::Enum` to its operation; `Plan` prints only,
//!   `Apply`/`Install`/`Pin` print then apply unless `DryRun`.
//! - `MUST` resolve manifests only through `Policy::Scope::Discover` for the
//!   four plan-carrying operations (mechanism: `Plan::Build::Fn` is called only
//!   from `Plan::Print::Fn` and `Plan::Carry::Fn`).
//! - `MUST NOT` run a program under `DryRun` (mechanism: `Plan::Carry::Fn`
//!   matches `DryRun` before `Apply::Fn`; `Tool::Fn` and `Verify::Fn` receive
//!   `DryRun`).
//! - Refuses a discovery, plan, apply, tool or verify failure (mechanism:
//!   `Type` `Result` propagated by `?`).
//!
//! ## Limits
//!
//! - Does not resolve `LandRoot`; the caller resolves it so every operation
//!   reads the same root.
//! - Does not own discovery, planning, rendering or command execution; those
//!   live in the operation modules.
//! - `Scopes` goes through `Policy::Scope::Show` directly, not `Plan`.
//!
//! Implementation detail: `Plan::Print::Fn`, `Plan::Carry::Fn` and
//! `Plan::Build::Fn` are used by `Fn` alone, and each names one way an
//! operation reaches a plan.

pub mod Plan;

/// Run one update operation over the tree.
pub fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::MaintainPolicy,

	Operation:Verb::ContractVerbEnumType,

	Ecosystem:Option<Kind::ManifestKindEnum>,

	DryRun:bool,

	Install:bool,
) -> ErrorResultType<()> {

	match Operation {
		Verb::ContractVerbEnumType::Tools => Tool::Fn(LandRoot, Install, DryRun),

		Verb::ContractVerbEnumType::Verify => Verify::Fn(Resolved, LandRoot, DryRun),

		Verb::ContractVerbEnumType::Scopes => {
			crate::Policy::Scope::Show::Fn(LandRoot, Resolved, Ecosystem)
		},

		Verb::ContractVerbEnumType::Plan => {
			crate::Update::Execution::Run::Plan::Print::Fn(
				LandRoot,

				Resolved,

				Ecosystem,

				Intent::ModelIntent::Update,
			)
		},

		Verb::ContractVerbEnumType::Apply => {
			crate::Update::Execution::Run::Plan::Carry::Fn(
				LandRoot,

				Resolved,

				Ecosystem,

				Intent::ModelIntent::Update,

				DryRun,
			)
		},

		Verb::ContractVerbEnumType::Install => {
			crate::Update::Execution::Run::Plan::Carry::Fn(
				LandRoot,

				Resolved,

				Ecosystem,

				Intent::ModelIntent::Install,

				DryRun,
			)
		},

		Verb::ContractVerbEnumType::Pin => {
			crate::Update::Execution::Run::Plan::Carry::Fn(
				LandRoot,

				Resolved,

				Ecosystem,

				Intent::ModelIntent::Pin,

				DryRun,
			)
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Manifest::Kind;

use crate::{
	Update::{
		Contract::Verb,
		Execution::{Apply, Show},
		Inventory::{Tool, Verify},
		Planning::Plan::Model::Intent,
	},
};
