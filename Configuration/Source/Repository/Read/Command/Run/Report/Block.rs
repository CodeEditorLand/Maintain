//! # Repository::Read::Command::Run::Report::Block: one repository's report for one operation
//!
//! ## Contract
//!
//! - `Fn(Target:&Repository::Struct, Operation:Verb::Enum, DryRun:bool) ->
//!   Type<String>`: render one repository's block for `Operation`: `Show::Fn`
//!   for `Status`, a `Line::Fn` over the operation's result for `Hooks`,
//!   `Sync`, `Absorb`, `Garbage`, `CommitGraph`, `PruneRemote`, `Transport` and
//!   `Origin`, and an empty string for every operation `Run::Fn` dispatches
//!   itself.
//! - `MUST` return the block as a value, never print from inside a worker
//!   (mechanism: `Type<String>` return).
//! - `MUST` name every `Verb::Enum` variant with an arm (mechanism: exhaustive
//!   `match`).
//! - Refuses a selected operation's failure by returning it (mechanism:
//!   `Result` via `?`).
//!
//! ## Limits
//!
//! - Does not run a tree-wide operation; its arm is empty because `Run::Fn`
//!   dispatches those before a block is built. `Transport` is the exception:
//!   `Run`'s Transport arm calls this block per target.
//! - Does not decide the text of a line; `Line`, `Show` and each operation own
//!   it.
//!
//! Because: the dispatcher runs one operation over every repository, and each
//! repository renders its own block so a parallel pass prints in tree order
//! without interleaving.

/// The report one repository produces for one operation.
///
/// # Errors
///
/// Returns the error of the selected operation, or of `Show::Fn` for
/// `Status`.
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

				&crate::Repository::Upkeep::Health::Hook::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::Sync => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Repository::Gitlink::Sync::Sync::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::Absorb => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Repository::Gitlink::Sync::Absorb::Fn(Target, DryRun)?,
			)
		},

		Verb::Enum::Garbage => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Repository::Upkeep::Health::Garbage::Fn(
					Target, DryRun,
				)?,
			)
		},

		Verb::Enum::CommitGraph => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Repository::Upkeep::Health::CommitGraph::Fn(
					Target, DryRun,
				)?,
			)
		},

		Verb::Enum::PruneRemote => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Repository::Upkeep::Health::PruneRemote::Fn(
					Target, DryRun,
				)?,
			)
		},

		Verb::Enum::Transport => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Repository::RemoteAccess::Auth::Transport::Fn(
					Target, DryRun,
				)?,
			)
		},

		Verb::Enum::Origin => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Repository::RemoteAccess::Auth::Origin::Fn(
					Target, DryRun,
				)?,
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

use crate::{
	Repository::Read::Command::{
		Run::Report::{Line, Show},
		Verb,
	},
	Runtime::Error::Result::Type,
};
