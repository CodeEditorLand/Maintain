//! # Debug::Dump: the four facts every verb reads, printed in one pass
//!
//! ## What this is
//!
//! The dump: the root, the one-line policy summary, the policy fields a
//! reader checks first, every repository with its submodules, and the
//! manifest count of each ecosystem.
//!
//! ## Why it exists
//!
//! Every verb reads the same four things: the resolved policy, the root it
//! resolved, the repositories of the tree and the manifests the policy lets
//! see. When one verb behaves differently from another, the first question
//! is whether those four agree with what the reader expected, and answering
//! it should not take four commands and a guess about which one disagrees.
//!
//! The dump reads each of the four through the module that owns it, so what
//! it prints is what the verbs themselves see, not a second interpretation.
//!
//! ## What it refuses
//!
//! - A write: the dump reads and prints, and nothing else.
//! - A second reader: the policy comes from the policy context, the
//!   repositories from the repository context and the manifests from the
//!   policy's scope.
//! - A secret: only paths, counts and policy words are printed.
//! - A judgement: the dump reports what is there and never repairs it.
//!
//! Implementation detail: `Words`, `Repositories`, `Manifests` and `Word`
//! are the four sections `Fn` prints.

use std::path::Path;

use crate::Manifest::Kind;
use crate::Runtime::Error::Result::Type;

/// Print the policy, the root, the repositories and the manifest counts.
pub fn Fn(LandRoot:&Path) -> Type<()> {
	let Resolved = crate::Policy::Load::Fn(LandRoot)?;

	println!("root\t{}", LandRoot.display());
	println!("policy\t{}", crate::Policy::Describe::Fn(&Resolved));

	Words(&Resolved);

	Repositories(LandRoot)?;
	Manifests(LandRoot, &Resolved)?;

	Ok(())
}

/// Print the policy fields a reader checks first.
fn Words(Resolved:&crate::Policy::Struct) {
	println!("scope.roots\t{}", Resolved.Scope.Roots.join(", "));
	println!("scope.extra\t{}", Resolved.Scope.Extra.join(", "));
	println!("scope.exclude\t{}", Resolved.Scope.Exclude.join(", "));
	println!("dangerous.dependents\t{}", Resolved.Dangerous.Dependents);
	println!("dangerous.repos\t{}", Resolved.Dangerous.Repos.join(", "));
	println!("verify.command\t{}", Resolved.Verify.Command);
	println!("verify.timeout\t{}", Resolved.Verify.Timeout);
	println!("registry.chain\t{}", Resolved.Registry.Chain.len());
}

/// Print every repository of the tree and the submodules it declares.
fn Repositories(LandRoot:&Path) -> Type<()> {
	for Each in crate::Repository::Tree::Fn(LandRoot)? {
		println!("repo\t{}\t{}", Each.Name, Each.Path.display());

		for Nested in crate::Repository::Submodules::Fn(&Each)? {
			let State = match Nested.Initialised {
				true => "initialised",

				false => "declared",
			};

			println!(
				"  submodule\t{}\t{}\t{}\t{}",
				Nested.Name,
				Nested.Path.display(),
				State,
				Nested.URL
			);
		}
	}

	Ok(())
}

/// Print how many manifests of each ecosystem the policy lets see.
fn Manifests(LandRoot:&Path, Resolved:&crate::Policy::Struct) -> Type<()> {
	let Found = crate::Policy::Scope::Discover::Fn(LandRoot, Resolved)?;

	for Each in [Kind::Enum::Cargo, Kind::Enum::NPM, Kind::Enum::Python] {
		let Count = Found.iter().filter(|Row| Row.Kind == Each).count();

		println!("manifest\t{}\t{}", Word(&Each), Count);
	}

	println!("manifest\ttotal\t{}", Found.len());

	Ok(())
}

/// The word the dump prints for one ecosystem.
fn Word(Kind:&Kind::Enum) -> &'static str {
	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}
