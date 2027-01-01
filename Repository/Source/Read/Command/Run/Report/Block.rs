//! # Repository::Read::Command::Run::Report::Block: one repository's report for one operation
//!
//! ## Contract
//!
//! - `Fn(Target:&Repository::RepositoryRepository, Operation:Verb::CommandVerbEnum, DryRun:bool) ->
//!   Type<String>`: render one repository's block for `Operation`: `Show::Fn`
//!   for `Status`, a `Line::Fn` over the operation's result for `Hooks`,
//!   `Sync`, `Absorb`, `Garbage`, `CommitGraph`, `PruneRemote`, `Transport` and
//!   `Origin`, and an empty string for every operation `Run::Fn` dispatches
//!   itself.
//! - `MUST` return the block as a value, never print from inside a worker
//!   (mechanism: `Type<String>` return).
//! - `MUST` name every `Verb::CommandVerbEnum` variant with an arm (mechanism: exhaustive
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
	Target:&crate::RepositoryRepository,

	Operation:Verb::CommandVerbEnum,

	DryRun:bool,
) -> ErrorResultType<String> {

	let mut Out = String::new();

	match Operation {
		Verb::CommandVerbEnum::Status => Show::Fn(&mut Out, Target)?,

		Verb::CommandVerbEnum::Hooks => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Upkeep::Health::Hook::Fn(Target, DryRun)?,
			)
		},

		Verb::CommandVerbEnum::Sync => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Gitlink::Sync::Sync::Fn(Target, DryRun)?,
			)
		},

		Verb::CommandVerbEnum::Absorb => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Gitlink::Sync::Absorb::Fn(Target, DryRun)?,
			)
		},

		Verb::CommandVerbEnum::Garbage => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Upkeep::Health::Garbage::Fn(Target, DryRun)?,
			)
		},

		Verb::CommandVerbEnum::CommitGraph => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Upkeep::Health::CommitGraph::Fn(Target, DryRun)?,
			)
		},

		Verb::CommandVerbEnum::PruneRemote => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::Upkeep::Health::PruneRemote::Fn(Target, DryRun)?,
			)
		},

		Verb::CommandVerbEnum::Transport => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::RemoteAccess::Auth::Transport::Fn(Target, DryRun)?,
			)
		},

		Verb::CommandVerbEnum::Origin => {
			Line::Fn(
				&mut Out,

				Target,

				&crate::RemoteAccess::Auth::Origin::Fn(Target, DryRun)?,
			)
		},

		Verb::CommandVerbEnum::Advance => {},

		Verb::CommandVerbEnum::Save => {},

		Verb::CommandVerbEnum::Init => {},

		Verb::CommandVerbEnum::Modules => {},

		Verb::CommandVerbEnum::Configure => {},

		Verb::CommandVerbEnum::Branch => {},

		Verb::CommandVerbEnum::License => {},

		Verb::CommandVerbEnum::Reset => {},

		Verb::CommandVerbEnum::Identity => {},

		Verb::CommandVerbEnum::Setting => {},

		Verb::CommandVerbEnum::Merge => {},

		Verb::CommandVerbEnum::Rebase => {},

		Verb::CommandVerbEnum::Pin => {},

		Verb::CommandVerbEnum::Default => {},

		Verb::CommandVerbEnum::Rename => {},
	}

	Ok(Out)
}

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Read::Command::{
	Run::Report::{Line, Show},
	Verb,
};
