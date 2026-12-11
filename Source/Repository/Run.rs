//! # Repository::Run: the `Repository` command, one operation over the tree
//!
//! ## What this is
//!
//! The dispatch: resolve the tree, run one operation over every repository
//! in parallel, and print each repository's block in walk order.
//!
//! ## Why it exists
//!
//! Every operation below has the same shape, so putting it in one place
//! means a new operation is a match arm rather than a second traversal, and
//! it means `DryRun` is honoured once for every operation instead of being
//! re-implemented in each verb.
//!
//! A repository operation is one git call or one status read, and the
//! repositories of this tree do not depend on each other. The pass
//! therefore runs through `Runtime::Pool`: each repository renders its own
//! block, the blocks are printed in tree order, and the output is the same
//! as a sequential run while the git work is spread over the machine.
//!
//! ## What it refuses
//!
//! - Its own root: the caller resolves it, so this verb reads the same root as
//!   every other verb in the binary.
//! - A private walk: the repositories come from `Tree`, never from a second
//!   enumeration here.
//! - Interleaved output: a worker builds a block and returns it, so one
//!   repository's lines never land inside another's.
//! - Output without an address: every line names the repository it is about,
//!   because one run covers many.
//!
//! Schema index: `Run` declares the dispatcher and its five relations.

use std::path::Path;

use crate::{
	Repository::{Depth, Verb},
	Runtime::{Error::Result::Type, Pool},
};

pub mod Block;

pub mod Label;

pub mod Line;

pub mod Show;

pub mod State;

/// Run one repository operation over every repository of the tree.
pub fn Fn(
	Root:&Path,

	Whole:bool,

	Operation:Verb::Enum,

	DryRun:bool,

	Name:Option<&str>,
) -> Type<()> {
	match Operation {
		Verb::Enum::Save => {
			return crate::Repository::Save::Fn(Root, Whole, DryRun);
		},

		// `Init` cannot use `Tree`: that walk only follows initialised
		// submodules, and this is the operation that makes them so.
		Verb::Enum::Init => {
			return crate::Repository::Init::Fn(Root, DryRun);
		},

		// `Modules` reads every `.gitmodules` once, so it walks the tree
		// itself instead of rendering one block per repository.
		Verb::Enum::Modules => {
			return crate::Repository::Modules::Fn(Root, DryRun);
		},

		// `Configure` edits every repository's remotes, one pass over the tree.
		Verb::Enum::Configure => {
			return crate::Repository::Configure::Fn(Root, Whole, DryRun);
		},

		// `Transport` edits every repository's remotes too, and runs
		// bottom-up: the deepest repository first, so a tree-wide pass
		// follows the order a gitlink chain would.
		Verb::Enum::Transport => {
			let mut Targets = crate::Repository::Scope::Fn(Root, Whole)?;

			Targets.sort_by(|Left, Right| {
				Depth::Fn(&Right.Path)
					.cmp(&Depth::Fn(&Left.Path))
					.then_with(|| Left.Path.cmp(&Right.Path))
			});

			if DryRun {
				println!("[dry-run] {} repositories", Targets.len());
			}

			for Target in &Targets {
				print!("{}", Block::Fn(Target, Operation, DryRun)?);
			}

			return Ok(());
		},

		// `Advance` pins, commits, pushes and syncs every repository,
		// deepest first, so the chain moves one commit at a time.
		Verb::Enum::Advance => {
			return crate::Repository::Advance::Fn(Root, Whole, DryRun);
		},

		// `Branch` moves every repository, so it walks the tree once.
		Verb::Enum::Branch => {
			return crate::Repository::Branch::Fn(
				Root,
				Whole,
				Name.unwrap_or("Current"),
				DryRun,
			);
		},

		// `License` renames files across every repository, one walk.
		Verb::Enum::License => {
			return crate::Repository::License::Fn(Root, Whole, DryRun);
		},

		// `Reset` moves every mirror, so it walks the tree once.
		Verb::Enum::Reset => {
			return crate::Repository::Reset::Fn(
				Root,
				Whole,
				Name.unwrap_or("Current"),
				DryRun,
			);
		},

		// `Identity` caches config keys for every repository, one walk.
		Verb::Enum::Identity => {
			return crate::Repository::Identity::Fn(Root, Whole, DryRun);
		},

		// `Setting` issues six `gh api` calls per repository.
		Verb::Enum::Setting => {
			return crate::Repository::Setting::Fn(Root, Whole, DryRun);
		},

		// `Merge` brings the parent's branch into every repository.
		Verb::Enum::Merge => {
			return crate::Repository::Merge::Fn(Root, Whole, DryRun);
		},

		// `Rebase` brings every `Integration` up to its `Current`.
		Verb::Enum::Rebase => {
			return crate::Repository::Rebase::Fn(Root, Whole, DryRun);
		},

		// `Pin` records the moved gitlinks of this repository's own index.
		Verb::Enum::Pin => {
			return crate::Repository::Pin::Fn(Root, Whole, DryRun);
		},

		// `Default` sets the remote default branch of every repository.
		Verb::Enum::Default => {
			return crate::Repository::Default::Fn(
				Root,
				Whole,
				Name.unwrap_or("Current"),
				DryRun,
			);
		},

		// `Rename` rewrites the GitHub name of every repository.
		Verb::Enum::Rename => {
			return crate::Repository::Rename::Fn(Root, Whole, DryRun);
		},

		_ => {},
	}

	let Targets = crate::Repository::Scope::Fn(Root, Whole)?;

	if DryRun {
		println!("[dry-run] {} repositories", Targets.len());
	}

	let Blocks = Pool::Fn(&Targets, |Target| Block::Fn(Target, Operation, DryRun))?;

	for Each in Blocks {
		print!("{}", Each);
	}

	Ok(())
}


