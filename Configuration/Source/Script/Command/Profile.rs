//! # Script::Command::Profile: list, show or validate the build profiles
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <Chosen>, <Name>, <DryRun>) -> Type<()>`: runs one
//!   `Action::ContractActionEnum` against `.vscode/land-config.json` or one of
//!   the two static tables.
//! - `MUST` read the profiles from `Configuration::Load::Workspace`, never a
//!   second list (mechanism: `Source::Load::Fn`).
//! - `MUST` refuse a missing profile name for `Query::Show::Fn` and
//!   `Query::Validate::Fn` (mechanism: `Enum::Refused` in `Query::Show::Fn` and
//!   `Query::Validate::Fn`).
//! - `MUST` refuse an unknown profile name (mechanism: `Enum::Refused` in
//!   `Query::Show::Fn` and `Query::Validate::Fn`).
//! - `MUST NOT` write: every action prints, so `<DryRun>` is unused.
//!
//! ## Limits
//!
//! - Does not validate a profile's environment or features against the build;
//!   it only checks that the name is declared.
//! - Does not read `.vscode/land-config.json` for `Tables::Workbenches::Fn` or
//!   `Tables::Features::Fn`: those two tables are static text.
//!
//! Implementation detail: `Source::Load::Fn`, `Query::List::Fn`,
//! `Query::Show::Fn`, `Query::Validate::Fn`, `Tables::Workbenches::Fn`,
//! `Tables::Features::Fn` and `Tables::Header::Fn` are the renderers `Fn`
//! calls.

pub mod Query;

pub mod Source;

pub mod Tables;

/// Run one `profile` action.
///
/// # Errors
///
/// Returns `Enum::Refused` when the configuration cannot be loaded, when a
/// required profile name is missing, or when the profile is unknown.
pub fn Fn(
	LandRoot: &Path,

	Chosen: Action::ContractActionEnum,

	Name: Option<&str>,

	_DryRun: bool,
) -> ErrorResultType<()> {
	match Chosen {
		Action::ContractActionEnum::List => {
			crate::Script::Command::Profile::Query::List::Fn(LandRoot)
		},

		Action::ContractActionEnum::Show => {
			crate::Script::Command::Profile::Query::Show::Fn(LandRoot, Name)
		},

		Action::ContractActionEnum::Validate => {
			crate::Script::Command::Profile::Query::Validate::Fn(LandRoot, Name)
		},

		Action::ContractActionEnum::Workbenches => {
			crate::Script::Command::Profile::Tables::Workbenches::Fn();

			Ok(())
		},

		Action::ContractActionEnum::Features => {
			crate::Script::Command::Profile::Tables::Features::Fn();

			Ok(())
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::{Configuration, Script::Contract::Action};
