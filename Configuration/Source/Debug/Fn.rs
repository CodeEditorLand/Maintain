//! # Debug::Fn: print the four facts every verb reads
//!
//! ## Contract
//!
//! - `Fn(LandRoot) -> Error::Result::Type<()>`: prints the root, the policy
//!   summary, the policy fields, every repository with its submodules, and the
//!   manifest counts per ecosystem.
//! - `MUST` read each fact through its owning module: `Policy::Defaults`,
//!   `Policy::Describe`, `Repository::Read::Walk::Tree`,
//!   `Repository::Gitlink::Declare::Submodules` and `Policy::Scope::Discover`.
//! - Refuses a failed load or scan by returning `Err` (mechanism: `Result` and
//!   `?`).
//!
//! ## Limits
//!
//! - Does not write, repair or judge anything: it only reads and prints.
//! - Does not print secrets: only paths, counts and policy words.

/// Print the policy, the root, the repositories and the manifest counts.
pub fn Fn(LandRoot:&Path) -> ErrorResultType<()> {

	let Resolved = crate::Policy::Defaults::Fn();

	println!("root\t{}", LandRoot.display());

	println!("policy\t{}", crate::Policy::Describe::Fn(&Resolved));

	super::Words::Fn(&Resolved);

	super::Repositories::Fn(LandRoot)?;

	super::Manifests::Fn(LandRoot, &Resolved)?;

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
