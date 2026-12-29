//! # Integration::Fn: print every repository's branch state, never merge
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Apply:bool) -> Type<()>`: prints one block per
//!   repository with branch, upstream, ahead/behind distance and change count,
//!   then a note that nothing was written.
//! - `MUST NOT` merge, push or move a reference; the report is read-only.
//! - Refuses `Apply = true` (mechanism: `Result` returns `Enum::Refused`).
//! - `MUST` walk repositories through `Repository::Read::Walk::Tree` and read
//!   changes through `Repository::Read::State::Status::Fn`.
//!
//! ## Limits
//!
//! - Ahead/behind distance collapses to `(0, 0)` when `graph_ahead_behind`
//!   fails or a revision cannot be resolved.
//! - Does not verify that the printed branch is safe to merge; the decision
//!   stays the owner's.

/// Print the branch state of every repository, and never merge.
///
/// # Errors
///
/// Returns `Enum::Refused` when `Apply` is true, and propagates errors from
/// `Repository::Read::Walk::Tree`, the pool, repository open, status and git
/// graph reads.
pub fn Fn(LandRoot:&Path, Apply:bool) -> Type<()> {
	if Apply {
		return Err(Enum::Refused(
			"merges stay the owner's action: this verb plans only".to_string(),
		));
	}

	let Tree = Tree::Fn(LandRoot)?;

	let Blocks =
		Pool::Ordered::Fn::Fn(&Tree, |Target| super::Block::Fn(Target))?;

	for Each in Blocks {
		print!("{}", Each);
	}

	println!("  note\tmerges stay the owner's action; nothing was written");

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Repository::Read::Walk::Tree,
};
use ::Runtime::Pool;
