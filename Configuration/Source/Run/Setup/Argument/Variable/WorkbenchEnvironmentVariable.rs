//! # Run::Setup::Argument::Variable::WorkbenchEnvironmentVariable: The variable overriding the workbench.

/// The variable overriding the workbench.
pub(crate) const Const:&str = "Workbench";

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
