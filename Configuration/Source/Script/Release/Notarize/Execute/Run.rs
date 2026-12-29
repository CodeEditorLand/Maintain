//! # Script::Release::Notarize::Execute::Run: Run one program through the command seam and return its captured output,

/// Run one program through the command seam and return its captured output,
/// masking every secret argument in the printed command line and in dry runs.
pub(crate) fn Fn(
	LandRoot:&Path,

	Program:&str,

	Args:&[String],

	Secrets:&[String],

	DryRun:bool,
) -> Type<Output> {
	let Borrowed:Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	let Printed:Vec<String> = Args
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
			Ok(Output { Code:0, Stdout:String::new(), Stderr:String::new() })
		},

		false => {
			let Done = Command::Run::Fn(Program, &Borrowed, LandRoot)?;

			match Done.Code {
				0 => Ok(Done),

				_ => {
					Err(Enum::Command(format!(
						"{}: {}",
						Program,
						Done.Stderr.trim()
					)))
				},
			}
		},
	}
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::Runtime::Command::{self, Output::Struct as Output};
