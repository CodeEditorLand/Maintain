//=============================================================================//
// File Path: Element/Maintain/Source/Function/Update/Run.rs
//=============================================================================//
// Module: Run
//
// Brief Description: The `update` verb: one intent over the whole tree.
//
// WHY THIS EXISTS:
// ================
//
// Six verbs ask six different questions about the same tree, and every one
// of them needs the same three things: the root, the policy and - except for
// the two that never look at a manifest - the scoped list of manifests.
// Putting the dispatch in one place means `--dry-run` is honoured once for
// every verb instead of being re-implemented per verb, and it means a new
// verb is one arm the compiler insists on rather than a second entry point.
//
// The manifest list is resolved only by the verbs that read one, so
// `update tools` and `update verify` never open a repository index and never
// fail because one cannot be opened.
//
// WHAT IT REFUSES:
// ================
//
// - Its own root: the caller resolves it, so every verb reads the same root.
// - A private discovery: the manifests come from `Scope`, never from a
//   second enumeration here.
// - A dry run that runs: every arm that would change something prints the
//   plan and stops when `--dry-run` is set.
// - A second spawn site: the arms reach programs through their own modules,
//   which reach `Function::Command`.
//=============================================================================//

use std::path::Path;

use crate::{
	Function::Scope,
	Interface::{
		Error::Result,
		Manifest::Kind::Kind,
		Plan::{Intent::Intent, Plan::Plan},
		Policy::Policy,
		Update::Verb::Verb,
	},
};

use super::{Apply, Show, Tools, Verify};

/// Run one update operation over the tree.
pub fn Fn(
	LandRoot:&Path,
	Resolved:&Policy,
	Operation:Verb,
	Ecosystem:Option<Kind>,
	DryRun:bool,
	Install:bool,
) -> Result<()> {
	match Operation {
		Verb::Tools => Tools::Fn(LandRoot, Install, DryRun),

		Verb::Verify => Verify::Fn(Resolved, LandRoot, DryRun),

		Verb::Scopes => Scope::Show(LandRoot, Resolved, Ecosystem),

		Verb::Plan => Print(LandRoot, Resolved, Ecosystem, Intent::Update),

		Verb::Apply => Carry(
			LandRoot,
			Resolved,
			Ecosystem,
			Intent::Update,
			DryRun,
		),

		Verb::Install => Carry(
			LandRoot,
			Resolved,
			Ecosystem,
			Intent::Install,
			DryRun,
		),

		Verb::Pin => Carry(
			LandRoot,
			Resolved,
			Ecosystem,
			Intent::Pin,
			DryRun,
		),
	}
}

/// Print the plan one intent decides.
fn Print(
	LandRoot:&Path,
	Resolved:&Policy,
	Ecosystem:Option<Kind>,
	Intent:Intent,
) -> Result<()> {
	Show::Fn(&Build(LandRoot, Resolved, Ecosystem, Intent)?);

	Ok(())
}

/// Print the plan one intent decides, then carry it out unless dry.
fn Carry(
	LandRoot:&Path,
	Resolved:&Policy,
	Ecosystem:Option<Kind>,
	Intent:Intent,
	DryRun:bool,
) -> Result<()> {
	let Plan = Build(LandRoot, Resolved, Ecosystem, Intent)?;

	Show::Fn(&Plan);

	match DryRun {
		true => Ok(()),

		false => {
			let _ = Apply::Fn(&Plan)?;

			Ok(())
		}
	}
}

/// Build the plan one intent decides over the manifests the policy allows.
fn Build(
	LandRoot:&Path,
	Resolved:&Policy,
	Ecosystem:Option<Kind>,
	Intent:Intent,
) -> Result<Plan> {
	let Targets = Scope::Fn(LandRoot, Resolved)?;

	super::Plan::Fn(LandRoot, Resolved, &Targets, Ecosystem, Intent)
}
