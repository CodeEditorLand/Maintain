//! # Run::Setup::CLI::Resolve::Relevant: Whether a variable belongs to the run system.

/// Whether a variable belongs to the run system.
pub(crate) fn Fn(Key:&str) -> bool {
	crate::Configuration::Profile::CLI::Merge::Relevant::Fn(
		Key,

		&[
			crate::Run::Values::Environment::Merge::Resolve::ShellVariables::Const,

			Common::Environment::Keys::Build::Const,
		],
	)
}

use std::{collections::HashMap, path::PathBuf};

use colored::Colorize;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	CLI::Run::Contract::{Argument::Struct, Verb::Enum as Verb},
	Configuration,
	Configuration::Profile::Struct as Profile,
};
use ::Runtime::Command::Stream;
