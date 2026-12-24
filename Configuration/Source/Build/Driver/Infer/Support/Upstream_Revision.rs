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
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Upstream_Revision;
use crate::Build::Driver::Infer::Contract::Context::Struct as Context;
use crate::Build::Driver::Infer::Hook::Scan::Fn as Scan;
use crate::Build::Driver::Infer::Support::Run_Rest::Fn as Run_Rest;
use crate::Build::Driver::Infer::Hook::Parse::Fn as Parse;
use crate::Build::Driver::Infer::Hook::Extract::Fn as Extract;
use crate::Build::Driver::Infer::Hook::Lower::Fn as Lower;
use crate::Build::Driver::Infer::Hook::Project::Fn as Project;
use crate::Build::Driver::Infer::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Infer::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Infer::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Infer::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Infer::Fn as CLI;
