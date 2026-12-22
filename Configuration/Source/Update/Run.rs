//! # Update::Run: the `Update` verb, one intent over the whole tree
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Resolved, Operation, Ecosystem, DryRun, Install) ->
//!   Type<()>`: dispatch one `Verb::Enum` to its operation; `Plan` prints only,
//!   `Apply`/`Install`/`Pin` print then apply unless `DryRun`.
//! - `MUST` resolve manifests only through `Policy::Scope::Discover` for the
//!   four plan-carrying operations (mechanism: `Build` is called only from
//!   `Print` and `Carry`).
//! - `MUST NOT` run a program under `DryRun` (mechanism: `Carry` matches
//!   `DryRun` before `Apply::Fn`; `Tool::Fn` and `Verify::Fn` receive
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
//! Implementation detail: `Print`, `Carry` and `Build` are used by `Fn`
//! alone, and each names one way an operation reaches a plan.

use std::path::Path;

use crate::{
	Manifest::Kind,
	Runtime::Error::Result::Type,
	Update::{Apply, Plan, Plan::Intent, Show, Tool, Verb, Verify},
};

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
			Print(LandRoot, Resolved, Ecosystem, Intent::Enum::Update)
		},

		Verb::Enum::Apply => {
			Carry(LandRoot, Resolved, Ecosystem, Intent::Enum::Update, DryRun)
		},

		Verb::Enum::Install => {
			Carry(LandRoot, Resolved, Ecosystem, Intent::Enum::Install, DryRun)
		},

		Verb::Enum::Pin => {
			Carry(LandRoot, Resolved, Ecosystem, Intent::Enum::Pin, DryRun)
		},
	}
}

/// Print the plan one intent decides.
fn Print(
	LandRoot:&Path,

	Resolved:&crate::Policy::Struct,

	Ecosystem:Option<Kind::Enum>,

	Intent:Intent::Enum,
) -> Type<()> {

	Show::Fn(&Build(LandRoot, Resolved, Ecosystem, Intent)?);

	Ok(())
}

/// Print the plan one intent decides, then carry it out unless dry.
fn Carry(
	LandRoot:&Path,

	Resolved:&crate::Policy::Struct,

	Ecosystem:Option<Kind::Enum>,

	Intent:Intent::Enum,

	DryRun:bool,
) -> Type<()> {

	let Decided = Build(LandRoot, Resolved, Ecosystem, Intent)?;

	Show::Fn(&Decided);

	match DryRun {
		true => Ok(()),

		false => {
			let _ = Apply::Fn(&Decided)?;

			Ok(())
		},
	}
}

/// Build the plan one intent decides over the manifests the policy allows.
fn Build(
	LandRoot:&Path,

	Resolved:&crate::Policy::Struct,

	Ecosystem:Option<Kind::Enum>,

	Intent:Intent::Enum,
) -> Type<Plan::Struct> {

	let Targets = crate::Policy::Scope::Discover::Fn(LandRoot, Resolved)?;

	Plan::Build::Fn(LandRoot, Resolved, &Targets, Ecosystem, Intent)
}
