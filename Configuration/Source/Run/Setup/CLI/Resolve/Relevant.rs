//! # Run::Setup::CLI::Resolve::Relevant: Whether a variable belongs to the run system.

/// Whether a variable belongs to the run system.
pub(crate) fn Fn(Key: &str) -> bool {
	crate::Configuration::Profile::CLI::Merge::Relevant::Fn(
		Key,
		&[
			Common::Environment::Keys::Shell::Const,
			Common::Environment::Keys::Build::Const,
		],
	)
}

use colored::Colorize;

use crate::{
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};
