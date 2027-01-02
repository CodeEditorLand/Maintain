//! # Build::Driver::Infer::Support::Run_Rest: run one child command in the Rest directory with the profile environment, refusing a non-zero exit by name

/// Run one child command in the Rest directory with the profile environment,
/// refusing a non-zero exit by name.
pub(crate) fn Fn(Context: &Context, Args: &[&str]) -> Result<(), String> {
	let Directory = Context.Root.join("Element/Rest");

	let Pairs: Vec<(&str, &str)> = Context
		.Environment
		.iter()
		.map(|(Key, Value)| (Key.as_str(), Value.as_str()))
		.collect();

	let Command = format!("Rest {}", Args.join(" "));

	let Code =
		::Runtime::Command::Stream::Fn(&Context.Rest, Args, &Directory, &Pairs)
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

use crate::Build::Driver::Infer::{
	Contract::Context::ContractContextRowType as Context,
	Pipeline::Run::Fn as Run,
};
use self::Fn as Run_Rest;
