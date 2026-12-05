
//! # Runtime::Command::Run: run a program and capture its result
//!
//! ## What this is
//!
//! The captured seam: start one program with a list of arguments in one
//! directory, close its input, and return its exit code and both streams.
//!
//! ## Why it exists
//!
//! A verb reads output, so the seam must capture it. Closing standard input
//! is what makes a non-interactive run impossible to hang on a prompt.
//!
//! ## What it refuses
//!
//! - A shell: the arguments are a list.
//! - Inherited streams: both are captured whole.
//! - A non-zero exit as an error: only a program that will not start is.

use std::path::Path;
use std::process::Stdio;

use crate::Runtime::Command::Output::Struct;
use crate::Runtime::Error::{Enum, Result::Type};

/// Run a program to completion and capture its exit code and streams.
pub fn Fn(Program:&str, Args:&[&str], Cwd:&Path) -> Type<Struct> {
	let Done = std::process::Command::new(Program)
		.args(Args)
		.current_dir(Cwd)
		.stdin(Stdio::null())
		.output()
		.map_err(|Cause| {
			Enum::Command(format!("{}: {}", Program, Cause))
		})?;

	Ok(Struct {
		Code: Done.status.code().unwrap_or(-1),

		Stdout: String::from_utf8_lossy(&Done.stdout).into_owned(),

		Stderr: String::from_utf8_lossy(&Done.stderr).into_owned(),
	})
}
