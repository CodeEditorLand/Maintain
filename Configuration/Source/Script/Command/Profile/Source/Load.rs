//! # Script::Command::Profile::Source::Load: Load the workspace configuration whose profiles this module reports.

/// Load the workspace configuration whose profiles this module reports.
pub(crate) fn Fn(LandRoot:&Path) -> Type<Configuration::Struct> {
	Configuration::Load::Workspace::Fn(&M!(LandRoot |> Lossy)).map_err(
		|Cause| Enum::Refused(format!("configuration not loaded: {Cause}")),
	)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Configuration,
	Script::Contract::Action,
};
