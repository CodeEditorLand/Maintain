//! # Build::Driver::Infer::Hook::Project: The `project` hook: run `Rest Model` (re-emit the Element's projections

/// The `project` hook: run `Rest Model` (re-emit the Element's projections
/// from the store), then digest the pass over the profile.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	Run_Rest(Context, &[Rest::CLI::Parser::Registry::Model])?;

	Ok(Outcome {
		Command:String::from("Rest Model"),

		Digest:Projective::File::Digest_Of::Fn(&format!(
			"project|{}|Rest Model",

			Context.Profile
		)),

		Gate:String::from("Rest Model exited 0"),

		Receipt:String::new(),
	})
}

use std::path::PathBuf;

use crate::Build::Driver::{
	Infer::{
		Contract::Context::Struct as Context,
		Fn as CLI,
		Hook::{
			Extract::Fn as Extract,
			Lower::Fn as Lower,
			Parse::Fn as Parse,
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

use self::Fn as Project;
