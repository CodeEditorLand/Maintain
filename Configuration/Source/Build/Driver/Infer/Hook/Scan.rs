//! # Build::Driver::Infer::Hook::Scan: The `scan` hook: the pinned upstream root must exist; digest the scan

/// The `scan` hook: the pinned upstream root must exist; digest the scan
/// input over the profile and the upstream address.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	let Upstream = Context.Root.join("Dependency/Microsoft/Dependency/Editor");

	M!(Guard(
		Upstream.is_dir(),

		format!("upstream absent: {}", Upstream.display())
	));

	Ok(Outcome {
		Command:String::from("Rest facts scan"),

		Digest:Projective::File::Digest_Of::Fn(&format!(
			"scan|{}|Dependency/Microsoft/Dependency/Editor",

			Context.Profile
		)),

		Gate:String::from("upstream present"),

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
			Project::Fn as Project,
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

use self::Fn as Scan;
