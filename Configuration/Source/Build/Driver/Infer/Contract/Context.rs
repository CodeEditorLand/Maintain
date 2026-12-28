//! # Build::Driver::Infer::Contract::Context: What one inference hook is handed.

/// What one inference hook is handed.
pub struct Struct {

	/// The profile name the plan was derived for.
	pub Profile:String,

	/// The knowledge store path.
	pub Knowledge:PathBuf,

	/// The Land root.
	pub Root:PathBuf,

	/// The resolved `Rest` binary, absolute and profile-ordered.
	pub Rest:String,

	/// The profile environment pairs passed to child processes.
	pub Environment:Vec<(String, String)>,
}

use std::path::PathBuf;

use crate::Build::Driver::{
	Infer::{
		Fn as CLI,
		Hook::{
			Extract::Fn as Extract,
			Lower::Fn as Lower,
			Parse::Fn as Parse,
			Project::Fn as Project,
			Scan::Fn as Scan,
			Settle::Fn as Settle,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Support::{
			Run_Rest::Fn as Run_Rest,
			Upstream_Revision::Fn as Upstream_Revision,
		},
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Struct as Context;
