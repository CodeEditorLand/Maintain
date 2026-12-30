//! # Build::Driver::Infer::Support::Upstream_Revision: The pinned upstream revision: `git -C <upstream> rev-parse --short=11

/// The pinned upstream revision: `git -C <upstream> rev-parse --short=11
/// HEAD`, or `unknown` when git cannot answer.
pub(crate) fn Fn(Root:&std::path::Path) -> String {
	let Upstream = Root.join("Dependency/Microsoft/Dependency/Editor");

	let Upstream_Text = Upstream.to_string_lossy().into_owned();

	let Specification = Hosted::Process::Specification::New("git").With_Arguments([
		"-C",
		Upstream_Text.as_str(),
		"rev-parse",
		"--short=11",
		"HEAD",
	]);

	let Cancel = Hosted::Process::Cancellation::New();

	match Hosted::Process::Run::Block(&Specification, &Cancel) {
		Ok(Outcome) if Outcome.Success => {
			let Text = Outcome.Stdout.Text().trim().to_string();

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
