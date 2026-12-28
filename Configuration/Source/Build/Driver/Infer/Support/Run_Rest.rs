//! # Build::Driver::Infer::Support::Run_Rest: Run one child command in the Rest directory with the profile environment,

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
		Support::Upstream_Revision::Fn as Upstream_Revision,
	},
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
};

use self::Fn as Run_Rest;
