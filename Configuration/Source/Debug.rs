//! # Debug: the four facts every verb reads, printed in one pass
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Error::Result::Type<()>`: prints the root, the policy
//!   summary, the policy fields, every repository with its submodules, and the
//!   manifest counts per ecosystem.
//! - `MUST` read each fact through its owning module: `Policy::Defaults`,
//!   `Policy::Describe`, `Repository::Tree`, `Repository::Submodules` and
//!   `Policy::Scope::Discover`.
//! - Refuses a failed load or scan by returning `Err` (mechanism: `Result` and
//!   `?`).
//!
//! ## Limits
//!
//! - Does not write, repair or judge anything: it only reads and prints.
//! - Does not print secrets: only paths, counts and policy words.
//! - Does not guarantee output order beyond the order of the underlying
//!   repository and manifest readers.
//!
//! Implementation detail: `Words`, `Repositories`, `Manifests` and `Word`
//! are the four sections `Fn` prints.

use std::path::Path;

use crate::{Manifest::Kind, Runtime::Error::Result::Type};

/// Print the policy, the root, the repositories and the manifest counts.
pub fn Fn(LandRoot:&Path) -> Type<()> {

	let Resolved = crate::Policy::Defaults::Fn();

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
