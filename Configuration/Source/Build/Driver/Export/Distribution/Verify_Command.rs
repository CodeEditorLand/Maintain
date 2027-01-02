//! # Build::Driver::Export::Distribution::Verify_Command: run one verification program and refuse a non-zero exit, naming the setting that asked for the check

/// Run one verification program and refuse a non-zero exit, naming the
/// setting that asked for the check.
pub(crate) fn Fn(
	Context: &Context,

	Setting: &str,

	Program: &str,

	Args: &[&str],
) -> Result<(), String> {
	let Done = ::Runtime::Command::Run::Fn(Program, Args, &Context.Root)
		.map_err(|Cause| {
			format!("{Setting} but {Program} could not run: {Cause}")
		})?;

	if Done.Code != 0 {
		return Err(format!(
			"{Setting} but `{Program} {}` exited {}: {}",
			Args.join(" "),
			Done.Code,
			Done.Stderr.trim()
		));
	}

	Ok(())
}

use crate::Build::Driver::Export::{
	Contract::Context::ContractContextRowType as Context,
	Hook::Build::Fn as Build,
	Pipeline::Run::Fn as Run,
};
use self::Fn as Verify_Command;
