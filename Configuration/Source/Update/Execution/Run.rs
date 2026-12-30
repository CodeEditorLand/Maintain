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

	Resolved:&crate::Policy::Struct,

	Operation:Verb::Enum,

	Ecosystem:Option<Kind::Enum>,

	DryRun:bool,

	Install:bool,
) -> Type<()> {
	match Operation {
		Verb::Enum::Tools => Tool::Fn(LandRoot, Install, DryRun),

		Verb::Enum::Verify => Verify::Fn(Resolved, LandRoot, DryRun),

		Verb::Enum::Scopes => {
			crate::Policy::Scope::Show::Fn(LandRoot, Resolved, Ecosystem)
		},

		Verb::Enum::Plan => {
			crate::Update::Execution::Run::Plan::Print::Fn(
				LandRoot,
				Resolved,
				Ecosystem,
				Intent::Enum::Update,
			)
		},

		Verb::Enum::Apply => {
			crate::Update::Execution::Run::Plan::Carry::Fn(
				LandRoot,
				Resolved,
				Ecosystem,
				Intent::Enum::Update,
				DryRun,
			)
		},

		Verb::Enum::Install => {
			crate::Update::Execution::Run::Plan::Carry::Fn(
				LandRoot,
				Resolved,
				Ecosystem,
				Intent::Enum::Install,
				DryRun,
			)
		},

		Verb::Enum::Pin => {
			crate::Update::Execution::Run::Plan::Carry::Fn(
				LandRoot,
				Resolved,
				Ecosystem,
				Intent::Enum::Pin,
				DryRun,
			)
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;

use ::Manifest::Kind;
use crate::{
	Update::{
		Contract::Verb,
		Execution::{Apply, Show},
		Inventory::{Tool, Verify},
		Planning::Plan::Model::Intent,
	},
};
