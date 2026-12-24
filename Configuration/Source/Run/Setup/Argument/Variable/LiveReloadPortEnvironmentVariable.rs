//! # Run::Setup::Argument::Variable::LiveReloadPortEnvironmentVariable: The variable naming the live-reload port.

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

/// The variable naming the live-reload port.
pub(crate) const Const:&str = "LIVE_RELOAD_PORT";
