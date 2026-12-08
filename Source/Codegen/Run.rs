//! # Codegen::Run: the `Codegen` verb, one generator over the tree
//!
//! ## What this is
//!
//! The dispatcher: one operation, the root, and the answer to whether this
//! run may write.
//!
//! ## Why it exists
//!
//! Four generators ask four different questions about the same tree, and
//! every one of them needs the same two things: the root, and the answer to
//! whether this run may write. Putting the dispatch in one place means
//! `--DryRun` is honoured once for every generator instead of being
//! re-implemented per generator, and it means a new generator is one arm the
//! compiler insists on rather than a second entry point.
//!
//! ## What it refuses
//!
//! - Its own root: the caller resolves it, so every generator reads the same
//!   one.
//! - A private dry run: every arm receives the flag and decides with it.
//! - A second spawn site: the arms reach programs through their own modules,
//!   which reach `Runtime::Command`.

use std::path::Path;

use crate::Runtime::Error::Result::Type;
use super::{Identity, Product, RouteManifest, Show, Sync, Verb};

/// Run one code-generation operation over the tree.
///
/// Returns whether any artefact would have changed. `--check` is the caller
/// that reads it; a plain run ignores it and the generators keep writing.
pub fn Fn(LandRoot:&Path, Operation:Verb::Enum, DryRun:bool) -> Type<bool> {
	Show::Reset();

	match Operation {
		Verb::Enum::Product => Product::Merge::Fn(LandRoot, DryRun).map(|_| ())?,

		Verb::Enum::Identity => Identity::Generate::Fn(LandRoot, DryRun)?,

		Verb::Enum::Route => RouteManifest::Fn(LandRoot, DryRun)?,

		Verb::Enum::Sync => Sync::Fn(LandRoot, DryRun)?,
	}

	Ok(Show::Changed())
}
