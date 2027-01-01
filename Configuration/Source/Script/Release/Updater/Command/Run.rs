//! # Script::Release::Updater::Command::Run: Run one program through the command seam, or print it in a dry run.

/// Run one program through the command seam, or print it in a dry run.
pub(crate) fn Fn(
	LandRoot:&Path,

	Program:&str,

	Args:&[String],

	DryRun:bool,
) -> ErrorResultType<()> {

	let Borrowed:Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	println!("{}\t{}", Program, Borrowed.join(" "));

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

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::Runtime::Command;
