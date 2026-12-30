//! # Documentation::Run: the `Documentation` verb
//!
//! ## What this is
//!
//! The dispatcher: one operation, the root, and the answer to whether this run
//! may write. It resolves the covered trees once, so `Render` and `Verify`
//! cannot disagree about which trees exist.
//!
//! ## Why it exists
//!
//! Two operations ask two questions about the same set of trees. Putting the
//! resolution here means the scope is read once, and a new operation is one arm
//! the compiler insists on rather than a second entry point.
//!
//! ## What it refuses
//!
//! - Its own root: the caller resolves it, so every operation reads the same
//!   one.
//! - A private dry run: the flag reaches the operation that writes.
//! - A second dispatcher: `CLI::Run` calls this and invents nothing.

/// Run one documentation operation over the tree.
pub fn Fn(
	LandRoot:&Path,
	Operation:Verb::Enum,
	Only:&[String],
	DryRun:bool,
) -> Type<()> {
	let Targets = Scope::Resolve::Fn(LandRoot, Only)?;

	match Operation {
		Verb::Enum::Render => Render::Fn(LandRoot, &Targets, DryRun),

		Verb::Enum::Verify => Verify::Fn(LandRoot, &Targets),
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;

use crate::Documentation::{Render, Scope, Verb, Verify};
