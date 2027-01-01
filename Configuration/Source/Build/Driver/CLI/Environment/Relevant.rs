//! # Build::Driver::CLI::Environment::Relevant: Whether a variable belongs to the build system.

/// Whether a variable belongs to the build system.
pub(crate) fn Fn(Key:&str) -> bool {

	crate::Configuration::Profile::CLI::Merge::Relevant::Fn(
		Key,

		&[Common::Environment::Keys::Build::Const],
	)
}

use crate::{
	Build::Driver::CLI::{
		Resolve::{
			Build::Fn as Build,
		},
	},
	Configuration,
	Configuration::Profile::ConfigurationProfileRow as Profile,
};

use self::Fn as Relevant;
