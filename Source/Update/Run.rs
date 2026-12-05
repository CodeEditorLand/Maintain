
//! # Update::Run: the `Update` verb, one intent over the whole tree
//!
//! ## What this is
//!
//! The dispatcher: one operation, the root, the policy, the ecosystem
//! filter, and the two flags every operation honours.
//!
//! ## Why it exists
//!
//! Seven operations ask seven different questions about the same tree, and
//! every one of them needs the same three things: the root, the policy and -
//! except for the two that never look at a manifest - the scoped list of
//! manifests. Putting the dispatch in one place means `--DryRun` is honoured
//! once for every operation instead of being re-implemented per operation,
//! and it means a new operation is one arm the compiler insists on rather
//! than a second entry point.
//!
//! The manifest list is resolved only by the operations that read one, so
//! `Update Tools` and `Update Verify` never open a repository index and never
//! fail because one cannot be opened.
//!
//! ## What it refuses
//!
//! - Its own root: the caller resolves it, so every operation reads the same
//!   root.
//! - A private discovery: the manifests come from `Policy::Scope`, never
//!   from a second enumeration here.
//! - A dry run that runs: every arm that would change something prints the
//!   plan and stops when `--DryRun` is set.
//! - A second spawn site: the arms reach programs through their own modules,
//!   which reach `Runtime::Command`.
//!
//! Implementation detail: `Print`, `Carry` and `Build` are used by `Fn`
//! alone, and each names one way an operation reaches a plan.

use std::path::Path;

use crate::Manifest::Kind;
use crate::Runtime::Error::Result::Type;
use crate::Update::Plan::Intent;
use crate::Update::{Apply, Plan, Show, Tools, Verb, Verify};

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
		Verb::Enum::Tools => Tools::Fn(LandRoot, Install, DryRun),

		Verb::Enum::Verify => Verify::Fn(Resolved, LandRoot, DryRun),

		Verb::Enum::Scopes => {
			crate::Policy::Scope::Show::Fn(LandRoot, Resolved, Ecosystem)
		}

		Verb::Enum::Plan => {
			Print(LandRoot, Resolved, Ecosystem, Intent::Enum::Update)
		}

		Verb::Enum::Apply => Carry(
			LandRoot,
			Resolved,
			Ecosystem,
			Intent::Enum::Update,
			DryRun,
		),

		Verb::Enum::Install => Carry(
			LandRoot,
			Resolved,
			Ecosystem,
			Intent::Enum::Install,
			DryRun,
		),

		Verb::Enum::Pin => Carry(
			LandRoot,
			Resolved,
			Ecosystem,
			Intent::Enum::Pin,
			DryRun,
		),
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
		}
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
