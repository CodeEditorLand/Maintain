//! # Run::Setup::Argument::Variable::LevelEnvironmentVariable: The variable setting the log level.

use std::path::PathBuf;

use clap::Parser;

use crate::{
	Configuration::Parse::KeyValue,
	Run::Values::Fallback::{
		Const as DirectoryDefault,
		Switch::{
			DebugEnvironmentVariable::Const as DebugEnvironmentVariable,
			HotReloadEnvironmentVariable::Const as HotReloadEnvironmentVariable,
			ProfileDefault::Const as ProfileDefault,
			WatchEnvironmentVariable::Const as WatchEnvironmentVariable,
		},
	},
};

/// The variable setting the log level.
pub(crate) const Const:&str = "Level";
