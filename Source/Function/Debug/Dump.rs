//=============================================================================//
// File Path: Element/Maintain/Source/Function/Debug/Dump.rs
//=============================================================================//
// Module: Dump
//
// Brief Description: The facts a maintainer asks for when a pass misbehaves.
//
// WHY THIS EXISTS:
// ================
//
// Every verb reads the same four things: the resolved policy, the root it
// resolved, the repositories of the tree and the manifests the policy lets
// see. When one verb behaves differently from another, the first question
// is whether those four agree with what the reader expected, and answering
// it should not take four commands and a guess about which one disagrees.
//
// The dump reads each of the four through the module that owns it, so what
// it prints is what the verbs themselves see, not a second interpretation.
//
// WHAT IT REFUSES:
// ================
//
// - A write: the dump reads and prints, and nothing else.
// - A second reader: the policy comes from `Policy`, the repositories from
//   `Git::Tree` and the manifests from `Scope`.
// - A secret: only paths, counts and policy words are printed.
// - A judgement: the dump reports what is there and never repairs it.
//=============================================================================//

use std::path::Path;

use crate::{
	Function::{Describe, Git, Policy, Scope},
	Interface::{
		Error::Result,
		Manifest::Kind::Kind,
		Policy::Policy as Resolved,
	},
};

/// Print the policy, the root, the repositories and the manifest counts.
pub fn Fn(LandRoot:&Path) -> Result<()> {
	let Policy = Policy::Load(LandRoot)?;

	println!("root\t{}", LandRoot.display());
	println!("policy\t{}", Describe::Fn(&Policy));

	Words(&Policy);

	Repositories(LandRoot)?;
	Manifests(LandRoot, &Policy)?;

	Ok(())
}

/// Print the policy fields a reader checks first.
fn Words(Policy:&Resolved) {
	println!("scope.roots\t{}", Policy.Scope.Roots.join(", "));
	println!("scope.extra\t{}", Policy.Scope.Extra.join(", "));
	println!("scope.exclude\t{}", Policy.Scope.Exclude.join(", "));
	println!("dangerous.dependents\t{}", Policy.Dangerous.Dependents);
	println!("dangerous.repos\t{}", Policy.Dangerous.Repos.join(", "));
	println!("verify.command\t{}", Policy.Verify.Command);
	println!("verify.timeout\t{}", Policy.Verify.Timeout);
	println!("registry.chain\t{}", Policy.Registry.Chain.len());
}

/// Print every repository of the tree and the submodules it declares.
fn Repositories(LandRoot:&Path) -> Result<()> {
	for Each in Git::Tree::Fn(LandRoot)? {
		println!("repo\t{}\t{}", Each.Name, Each.Path.display());

		for Nested in Git::Submodules::Fn(&Each)? {
			let State = match Nested.Initialised {
				true => "initialised",

				false => "declared",
			};

			println!(
				"  submodule\t{}\t{}\t{}\t{}",
				Nested.Name,
				Nested.Path.display(),
				State,
				Nested.Url
			);
		}
	}

	Ok(())
}

/// Print how many manifests of each ecosystem the policy lets see.
fn Manifests(LandRoot:&Path, Policy:&Resolved) -> Result<()> {
	let Found = Scope::Fn(LandRoot, Policy)?;

	for Each in [Kind::Cargo, Kind::NPM, Kind::Python] {
		let Count = Found.iter().filter(|Row| Row.Kind == Each).count();

		println!("manifest\t{}\t{}", Word(&Each), Count);
	}

	println!("manifest\ttotal\t{}", Found.len());

	Ok(())
}

/// The word the dump prints for one ecosystem.
fn Word(Kind:&Kind) -> &'static str {
	match Kind {
		Kind::Cargo => "cargo",

		Kind::NPM => "npm",

		Kind::Python => "python",
	}
}
