//! # Build::Driver::Infer::Support::Upstream_Revision: The pinned upstream revision: `git -C <upstream> rev-parse --short=11

/// The pinned upstream revision: `git -C <upstream> rev-parse --short=11
/// HEAD`, or `unknown` when git cannot answer.
pub(crate) fn Fn(Root:&std::path::Path) -> String {

	let Upstream = Root.join("Dependency/Microsoft/Dependency/Editor");

	match std::process::Command::new("git")
		.args([
			"-C",

			&Upstream.to_string_lossy(),

			"rev-parse",

			"--short=11",

			"HEAD",
		])
		.output()

	{
		Ok(Each) if Each.status.success() => {
			let Text = String::from_utf8_lossy(&Each.stdout).trim().to_string();

			match Text.is_empty() {
				true => String::from("unknown"),

				false => Text,
			}
		},

		_ => String::from("unknown"),
	}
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
			Scan::Fn as Scan,
			Settle::Fn as Settle,
			Verify::Fn as Verify,
		},
		Pipeline::{Handler_For::Fn as Handler_For, Run::Fn as Run},
		Support::Run_Rest::Fn as Run_Rest,
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Upstream_Revision;
