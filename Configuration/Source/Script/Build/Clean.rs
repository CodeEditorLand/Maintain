//! # Script::Build::Clean: wipe every generated artefact before a clean build
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: when `Clean` is truthy
//!   (`Hosted::Text::Truthy`), removes the generated TypeScript, JavaScript and
//!   compiled output trees, recreates the Rust generated directories and bumps
//!   every `.proto` modification time.
//! - `MUST` do nothing and print a skip when `Clean` is not truthy (mechanism:
//!   the `Enabled` check in `Fn`).
//! - `MUST NOT` touch anything when `<DryRun>` is true: every step prints and
//!   returns `Ok(())` (mechanism: the `match DryRun` in `Remove`, `Create` and
//!   `Touch`).
//! - `MUST` skip `.proto` files under `node_modules`, `Target`, `target`,
//!   `Documentation` and `Dependency` (mechanism: `Keep` as the walk's fence).
//! - `MUST` route a filesystem failure as `Enum::IO` (mechanism: `map_err` in
//!   each step).
//!
//! ## Limits
//!
//! - Does not wipe the Rust generated directories: they are recreated, not
//!   removed, because they hold a tracked `mod.rs`.
//! - Does not bump a `.proto` the walk could not enter, or one under an
//!   excluded directory.
//!
//! Implementation detail: `Types`, `Rust`, `Scripts` and `Output` are the
//! four path lists, and `Protos`, `Keep`, `Remove`, `Create` and `Touch` are
//! the steps, all used by `Fn` alone.

pub mod Directory;

pub mod Paths;

pub mod Walk;

/// Wipe every generated artefact before a clean build.
///
/// # Errors
///
/// Returns `Enum::IO` when a removal, creation or touch fails.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<()> {
	if !Hosted::Environment::Read::String("Clean")
		.is_some_and(|Each| Hosted::Text::Truthy::Fn(&Each))
	{
		println!("clean\tskipped\tClean is not true");

		return Ok(());
	}

	for Each in crate::Script::Build::Clean::Paths::Types::Const {
		crate::Script::Build::Clean::Directory::Remove::Fn(
			&LandRoot.join(Each),
			DryRun,
		)?;
	}

	for Each in crate::Script::Build::Clean::Paths::Rust::Const {
		crate::Script::Build::Clean::Directory::Create::Fn(
			&LandRoot.join(Each),
			DryRun,
		)?;
	}

	for Each in crate::Script::Build::Clean::Walk::Protos::Fn(LandRoot) {
		crate::Script::Build::Clean::Directory::Touch::Fn(&Each, DryRun)?;
	}

	for Each in crate::Script::Build::Clean::Paths::Scripts::Const {
		crate::Script::Build::Clean::Directory::Remove::Fn(
			&LandRoot.join(Each),
			DryRun,
		)?;
	}

	for Each in crate::Script::Build::Clean::Paths::Output::Const {
		crate::Script::Build::Clean::Directory::Remove::Fn(
			&LandRoot.join(Each),
			DryRun,
		)?;
	}

	Ok(())
}

use std::{
	fs,
	path::{Component, Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Walk::Entry::Struct as Entry;
