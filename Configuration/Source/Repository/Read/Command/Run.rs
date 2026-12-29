//! # Repository::Read::Command::Run: the `Repository` command, one operation over the tree
//!
//! ## Contract
//!
//! - `Schema index:` declares the dispatcher (`Fn`) and its five relations:
//!   `Block` renders one repository's block, `Label` names a change kind,
//!   `Line` prints one repository line, `Show` renders the status block and
//!   `State` names a submodule's presence.
//! - `Fn(Root:&Path, Whole:bool, Operation:Verb::Enum, DryRun:bool,
//!   Name:Option<&str>) -> Type<()>`: dispatch `Operation` to the context that
//!   owns it; the per-repository operations run through `Block` on
//!   `Runtime::Pool` and print in tree order.
//! - `MUST` resolve the targets through `Scope::Fn`, never a second walk
//!   (mechanism: the one `Scope::Fn` call on the fallback path).
//! - `MUST NOT` interleave two repositories' output (mechanism: `Block::Fn`
//!   returns a `String` built in the worker and printed in order).
//! - Refuses a delegated operation's failure, and a scope, block or pool
//!   failure, by returning it (mechanism: `Result` via `?`).
//!
//! ## Limits
//!
//! - Does not own any operation's behaviour; each `Repository::<Verb>::Fn`
//!   does, and the operations that walk the tree themselves (`Init`, `Modules`,
//!   `Configure`, `Branch`, `License`, `Reset`, `Identity`, `Setting`, `Merge`,
//!   `Rebase`, `Pin`, `Default`, `Rename`, `Advance`, `Save`, `Transport`) have
//!   their own arm rather than the pooled `Block` path.
//! - Does not print an address for a line; `Block`, `Line` and `Show` do.
//! - Does not honour `DryRun` for a delegated operation; the operation does.
//!
//! Because: every operation has the same shape, so a new one is a match arm
//! rather than a second traversal, and `DryRun` is honoured once.

pub mod Report;

pub mod Word;

/// Run one repository operation over every repository of the tree.
///
/// # Errors
///
/// Returns the error of the selected operation, of `Scope::Fn`, `Block::Fn`
/// or `Pool::Ordered::Fn::Fn`.
pub fn Fn(
	Root:&Path,

	Whole:bool,

	Operation:Verb::Enum,

	DryRun:bool,

	Name:Option<&str>,
) -> Type<()> {
	match Operation {
		Verb::Enum::Save => {
			return crate::Repository::Upkeep::Commit::Save::Fn(
				Root, Whole, DryRun,
			);
		},

		// `Init` cannot use `Tree`: that walk only follows initialised
		// submodules, and this is the operation that makes them so.
		Verb::Enum::Init => {
			return crate::Repository::Gitlink::Sync::Init::Fn(Root, DryRun);
		},

		// `Module` reads every `.gitmodules` once, so it walks the tree
		// itself instead of rendering one block per repository.
		Verb::Enum::Modules => {
			return crate::Repository::Gitlink::Declare::Module::Fn(
				Root, DryRun,
			);
		},

		// `Configure` edits every repository's remotes, one pass over the tree.
		Verb::Enum::Configure => {
			return crate::Repository::RemoteAccess::Auth::Configure::Fn(
				Root, Whole, DryRun,
			);
		},

		// `Transport` edits every repository's remotes too, and runs
		// bottom-up: the deepest repository first, so a tree-wide pass
		// follows the order a gitlink chain would.
		Verb::Enum::Transport => {
			let mut Targets =
				crate::Repository::Read::Locate::Scope::Fn(Root, Whole)?;

			Targets.sort_by(|Left, Right| {
				Depth::Fn(&Right.Path)
					.cmp(&Depth::Fn(&Left.Path))
					.then_with(|| Left.Path.cmp(&Right.Path))
			});

			if DryRun {
				println!("[dry-run] {} repositories", Targets.len());
			}

			for Target in &Targets {
				print!("{}", Report::Block::Fn(Target, Operation, DryRun)?);
			}

			return Ok(());
		},

		// `Advance` pins, commits, pushes and syncs every repository,
		// deepest first, so the chain moves one commit at a time.
		Verb::Enum::Advance => {
			return crate::Repository::Upkeep::Mirror::Advance::Fn(
				Root, Whole, DryRun,
			);
		},

		// `Branch` moves every repository, so it walks the tree once.
		Verb::Enum::Branch => {
			return crate::Repository::Upkeep::Mirror::Branch::Fn(
				Root,
				Whole,
				Name.unwrap_or("Current"),
				DryRun,
			);
		},

		// `License` renames files across every repository, one walk.
		Verb::Enum::License => {
			return crate::Repository::Upkeep::Settings::License::Fn(
				Root, Whole, DryRun,
			);
		},

		// `Reset` moves every mirror, so it walks the tree once.
		Verb::Enum::Reset => {
			return crate::Repository::Upkeep::Commit::Reset::Fn(
				Root,
				Whole,
				Name.unwrap_or("Current"),
				DryRun,
			);
		},

		// `Identity` caches config keys for every repository, one walk.
		Verb::Enum::Identity => {
			return crate::Repository::Read::State::Identity::Fn(
				Root, Whole, DryRun,
			);
		},

		// `Setting` issues six `gh api` calls per repository.
		Verb::Enum::Setting => {
			return crate::Repository::Upkeep::Settings::Setting::Fn(
				Root, Whole, DryRun,
			);
		},

		// `Merge` brings the parent's branch into every repository.
		Verb::Enum::Merge => {
			return crate::Repository::Upkeep::Mirror::Merge::Fn(
				Root, Whole, DryRun,
			);
		},

		// `Rebase` brings every `Integration` up to its `Current`.
		Verb::Enum::Rebase => {
			return crate::Repository::Upkeep::Mirror::Rebase::Fn(
				Root, Whole, DryRun,
			);
		},

		// `Pin` records the moved gitlinks of this repository's own index.
		Verb::Enum::Pin => {
			return crate::Repository::Gitlink::Sync::Pin::Fn(
				Root, Whole, DryRun,
			);
		},

		// `Default` sets the remote default branch of every repository.
		Verb::Enum::Default => {
			return crate::Repository::Upkeep::Settings::Default::Fn(
				Root,
				Whole,
				Name.unwrap_or("Current"),
				DryRun,
			);
		},

		// `Rename` rewrites the GitHub name of every repository.
		Verb::Enum::Rename => {
			return crate::Repository::Upkeep::Settings::Rename::Fn(
				Root, Whole, DryRun,
			);
		},

		_ => {},
	}

	let Targets = crate::Repository::Read::Locate::Scope::Fn(Root, Whole)?;

	if DryRun {
		println!("[dry-run] {} repositories", Targets.len());
	}

	let Blocks = Pool::Ordered::Fn::Fn(&Targets, |Target| {
		Report::Block::Fn(Target, Operation, DryRun)
	})?;

	for Each in Blocks {
		print!("{}", Each);
	}

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Repository::Read::{Command::Verb, Walk::Depth},
};
use ::Runtime::Pool;
