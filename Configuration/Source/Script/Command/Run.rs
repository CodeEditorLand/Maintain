//! # Script::Command::Run: the `Script` verb, one script over the whole tree
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Operation>, <Chosen>, <Name>, <Event>, <Property>,
//!   <DryRun>) -> Type<()>`: dispatches one `Verb::Enum` arm to the module that
//!   owns the script.
//! - `MUST` match `Verb::Enum` exhaustively, so a new operation is a compile
//!   error until it has an arm (mechanism: `match Operation`).
//! - `MUST` pass `<DryRun>` to every arm, and `<LandRoot>` unchanged
//!   (mechanism: each arm's call).
//! - `MUST` default `Profile`'s action to `Action::Enum::List` when the caller
//!   gave none (mechanism: `Take_Some_Or` in the `Profile` arm).
//!
//! ## Limits
//!
//! - Does not resolve the Land root: the caller passes it, so every script
//!   reads the same one.
//! - Does not spawn a program: each arm reaches `Runtime::Command` through its
//!   own module.
//! - Does not inspect `<Name>`, `<Event>` or `<Property>`; each script module
//!   decides what it needs.

use std::path::Path;

use crate::Runtime::Error::Result::Type;
use crate::Script::Build::{Capture, Clean, Environment, Marker};
use crate::Script::Contract::{Action, Verb};
use crate::Script::Release::{Notarize, Sign, Updater};

use super::Profile;

/// Run one script operation over the tree.
///
/// # Errors
///
/// Returns the error of the chosen script arm.
pub fn Fn(
	LandRoot:&Path,

	Operation:Verb::Enum,

	Chosen:Option<Action::Enum>,

	Name:Option<&str>,

	Event:Option<&str>,

	Property:&[String],

	DryRun:bool,
) -> Type<()> {
	match Operation {
		Verb::Enum::Profile => {
			Profile::Fn(
				LandRoot,
				M!(Take_Some_Or(Chosen, Picked, Action::Enum::List)),
				Name,
				DryRun,
			)
		},

		Verb::Enum::Environment => Environment::Fn(LandRoot, DryRun),

		Verb::Enum::Marker => Marker::Fn(LandRoot, DryRun),

		Verb::Enum::Clean => Clean::Fn(LandRoot, DryRun),

		Verb::Enum::Capture => Capture::Fn(LandRoot, Event, Property, DryRun),

		Verb::Enum::Sign => Sign::Fn(LandRoot, DryRun),

		Verb::Enum::Notarize => Notarize::Fn(LandRoot, DryRun),

		Verb::Enum::Updater => Updater::Fn(LandRoot, DryRun),
	}
}
