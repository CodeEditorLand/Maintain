//! # Script::Build::Capture::Encode::Post: Post one payload with `curl`, through the one command seam.

/// Post one payload with `curl`, through the one command seam.
pub(crate) fn Fn(
	LandRoot: &Path,

	URL: &str,

	Payload: &str,
) -> ErrorResultType<()> {
	let Done = Command::Run::Fn(
		"curl",
		&[
			"--silent",
			"--show-error",
			"--max-time",
			"3",
			"-H",
			"Content-Type: application/json",
			"-d",
			Payload,
			URL,
		],
		LandRoot,
	)?;

	match Done.Code {
		0 => Ok(()),

		_ => {
			Err(RuntimeErrorEnum::Command(format!(
				"curl: {}",
				Done.Stderr.trim()
			)))
		},
	}
}

use std::{io::Read, path::Path};

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
use ::Runtime::Command;
