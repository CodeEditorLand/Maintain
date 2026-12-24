//! # Build::Driver::Infer::Support::Run_Rest: Run one child command in the Rest directory with the profile environment,

use std::path::PathBuf;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Run_Rest;
use crate::Build::Driver::Infer::Contract::Context::Struct as Context;
use crate::Build::Driver::Infer::Hook::Scan::Fn as Scan;
use crate::Build::Driver::Infer::Hook::Parse::Fn as Parse;
use crate::Build::Driver::Infer::Hook::Extract::Fn as Extract;
use crate::Build::Driver::Infer::Hook::Lower::Fn as Lower;
use crate::Build::Driver::Infer::Support::Upstream_Revision::Fn as Upstream_Revision;
use crate::Build::Driver::Infer::Hook::Project::Fn as Project;
use crate::Build::Driver::Infer::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Infer::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Infer::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Infer::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Infer::Fn as CLI;

/// Run one child command in the Rest directory with the profile environment,
/// refusing a non-zero exit by name.
pub(crate) fn Fn(Context:&Context, Args:&[&str]) -> Result<(), String> {
	let Directory = Context.Root.join("Element/Rest");

	let Pairs:Vec<(&str, &str)> = Context
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Command = format!("Rest {}", Args.join(" "));

	let Code = crate::Runtime::Command::Stream::Fn(
		&Context.Rest,
		Args,
		&Directory,
		&Pairs,
	)
	.map_err(|Cause| format!("{Command} could not run: {Cause}"))?;

	match Code == 0 {
		true => Ok(()),

		false => {
			Err(format!(
				"`{Command}` exited {Code}: the inference step did not \
				 complete"
			))
		},
	}
}
