//=============================================================================//
// File Path: Element/Maintain/Source/Function/Codegen/Run.rs
//=============================================================================//
// Module: Run
//
// Brief Description: The `codegen` verb: one generator over the whole tree.
//
// WHY THIS EXISTS:
// ================
//
// Four generators ask four different questions about the same tree, and
// every one of them needs the same two things: the root, and the answer to
// whether this run may write. Putting the dispatch in one place means
// `--dry-run` is honoured once for every generator instead of being
// re-implemented per generator, and it means a new generator is one arm the
// compiler insists on rather than a second entry point.
//
// WHAT IT REFUSES:
// ================
//
// - Its own root: the caller resolves it, so every generator reads the same
//   one.
// - A private dry run: every arm receives the flag and decides with it.
// - A second spawn site: the arms reach programs through their own modules,
//   which reach `Function::Command`.
//=============================================================================//

use std::path::Path;

use crate::Interface::{Codegen::Verb::Verb, Error::Result};

use super::{Identity, Product, RouteManifest, Sync};

/// Run one code-generation operation over the tree.
pub fn Fn(LandRoot:&Path, Operation:Verb, DryRun:bool) -> Result<()> {
	match Operation {
		Verb::Product => Product::Fn(LandRoot, DryRun).map(|_| ()),

		Verb::Identity => Identity::Fn(LandRoot, DryRun),

		Verb::Route => RouteManifest::Fn(LandRoot, DryRun),

		Verb::Sync => Sync::Fn(LandRoot, DryRun),
	}
}
