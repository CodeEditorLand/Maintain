//! # Repository::Run::Block: one repository's report for one operation
//!
//! ## What this is
//!
//! The match that turns one `Verb` into the text block printed for one
//! repository: a status rendering, or the message the verb returned.
//!
//! ## Why it exists
//!
//! The dispatcher runs one operation over every repository, and each
//! repository renders its own block so a parallel pass prints in tree order
//! without interleaving. Keeping the match here means the dispatcher names
//! the operation once and the block owns the vocabulary.
//!
//! ## What it refuses
//!
//! - A tree-wide operation: its arm is empty, because those verbs walk the
//!   tree themselves and never reach this block.
//! - Interleaved output: the block is a value returned to the caller, not a
//!   print from inside a worker.
//!
//! Implementation detail: `Fn` is the only function here.

use crate::{
	Repository::{
		Run::{Line, Show},
		Verb,
	},
	Runtime::Error::Result::Type,
};

/// The report one repository produces for one operation.
pub fn Fn(
	Target:&crate::Repository::Struct,

	Operation:Verb::Enum,

	DryRun:bool,
) -> Type<String> {
	let mut Out = String::new();

	match Operation {
		Verb::Enum::Status => Show::Fn(&mut Out, Target)?,

		Verb::Enum::Hooks => {
			Line::Fn(
				&mut Out,
				Target,
				&crate::Repository::Hooks::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::Sync => {
			Line::Fn(
				&mut Out,
				Target,
				&crate::Repository::Sync::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::Absorb => {
			Line::Fn(
				&mut Out,
				Target,
				&crate::Repository::Absorb::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::Garbage => {
			Line::Fn(
				&mut Out,
				Target,
				&crate::Repository::Garbage::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::CommitGraph => {
			Line::Fn(
				&mut Out,
				Target,
				&crate::Repository::CommitGraph::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::PruneRemote => {
			Line::Fn(
				&mut Out,
				Target,
				&crate::Repository::PruneRemote::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::Transport => {
			Line::Fn(
				&mut Out,
				Target,
				&crate::Repository::Transport::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::Origin => {
			Line::Fn(
				&mut Out,
				Target,
				&crate::Repository::Origin::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::Advance => {},

		Verb::Enum::Save => {},

		Verb::Enum::Init => {},

		Verb::Enum::Modules => {},

		Verb::Enum::Configure => {},

		Verb::Enum::Branch => {},

		Verb::Enum::License => {},

		Verb::Enum::Reset => {},

		Verb::Enum::Identity => {},

		Verb::Enum::Setting => {},

		Verb::Enum::Merge => {},

		Verb::Enum::Rebase => {},

		Verb::Enum::Pin => {},

		Verb::Enum::Default => {},

		Verb::Enum::Rename => {},
	}

	Ok(Out)
}
