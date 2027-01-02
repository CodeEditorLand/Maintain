//! # Script::Release::Sign::Support::Command::Run_Redacted: run one program through the command seam, masking each secret argument in the printed command line and in dry runs

/// Run one program through the command seam, masking each secret argument in
/// the printed command line and in dry runs.
pub(crate) fn Fn(
	LandRoot: &Path,

	Program: &str,

	Args: &[String],

	Secrets: &[String],

	DryRun: bool,
) -> ErrorResultType<()> {
	let Borrowed: Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	let Printed: Vec<String> = Args
		.iter()
		.map(|Each| {
			match Secrets
				.iter()
				.any(|Secret| !Secret.is_empty() && Secret == Each)
			{
				true => String::from("***"),

				false => Each.clone(),
			}
		})
		.collect();

	println!("{}\t{}", Program, Printed.join(" "));

	match DryRun {
		true => Ok(()),

		false => {
			let Done = Command::Run::Fn(Program, &Borrowed, LandRoot)?;

			match Done.Code {
				0 => Ok(()),

				_ => {
					Err(RuntimeErrorEnum::Command(format!(
						"{}: {}",
						Program,
						Done.Stderr.trim()
					)))
				},
			}
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Command;
