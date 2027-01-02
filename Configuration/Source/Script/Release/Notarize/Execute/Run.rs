//! # Script::Release::Notarize::Execute::Run: run one program through the command seam and return its captured output, masking every secret argument in the printed command line and in dry runs

/// Run one program through the command seam and return its captured output,
/// masking every secret argument in the printed command line and in dry runs.
pub(crate) fn Fn(
	LandRoot: &Path,

	Program: &str,

	Args: &[String],

	Secrets: &[String],

	DryRun: bool,
) -> ErrorResultType<Command::Output::CommandOutputRow> {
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
		true => {
			Ok(Command::Output::CommandOutputRow {
				Code: 0,
				Stdout: String::new(),
				Stderr: String::new(),
			})
		},

		false => {
			let Done = Command::Run::Fn(Program, &Borrowed, LandRoot)?;

			match Done.Code {
				0 => Ok(Done),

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
