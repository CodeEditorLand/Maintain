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
//! - `MUST` default `Profile`'s action to `Action::ContractActionEnum::List`
//!   when the caller gave none (mechanism: `Take_Some_Or` in the `Profile`
//!   arm).
//!
//! ## Limits
//!
//! - Does not resolve the Land root: the caller passes it, so every script
//!   reads the same one.
//! - Does not spawn a program: each arm reaches `Runtime::Command` through its
//!   own module.
//! - Does not inspect `<Name>`, `<Event>` or `<Property>`; each script module
//!   decides what it needs.

/// Run one script operation over the tree.
///
/// # Errors
///
/// Returns the error of the chosen script arm.
pub fn Fn(
	LandRoot: &Path,

	Operation: Verb::ContractVerbEnumType,

	Chosen: Option<Action::ContractActionEnum>,

	Name: Option<&str>,

	Event: Option<&str>,

	Property: &[String],

	DryRun: bool,
) -> ErrorResultType<()> {
	match Operation {
		Verb::ContractVerbEnumType::Profile => {
			Profile::Fn(
				LandRoot,
				M!(Take_Some_Or(
					Chosen,
					Picked,
					Action::ContractActionEnum::List
				)),
				Name,
				DryRun,
			)
		},

		Verb::ContractVerbEnumType::Environment => {
			Environment::Fn(LandRoot, DryRun)
		},

		Verb::ContractVerbEnumType::Marker => Marker::Fn(LandRoot, DryRun),

		Verb::ContractVerbEnumType::Clean => Clean::Fn(LandRoot, DryRun),

		Verb::ContractVerbEnumType::Capture => {
			Capture::Fn(LandRoot, Event, Property, DryRun)
		},

		Verb::ContractVerbEnumType::Sign => Sign::Fn(LandRoot, DryRun),

		Verb::ContractVerbEnumType::Notarize => Notarize::Fn(LandRoot, DryRun),

		Verb::ContractVerbEnumType::Updater => Updater::Fn(LandRoot, DryRun),
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use crate::Script::{
	Build::{Capture, Clean, Environment, Marker},
	Contract::{Action, Verb},
	Release::{Notarize, Sign, Updater},
};
use super::Profile;
