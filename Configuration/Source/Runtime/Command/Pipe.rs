//! # Runtime::Command::Pipe: run a program with text on standard input
//!
//! ## What this is
//!
//! The filtered seam: start one program with a list of arguments in one
//! directory, write the given text to its standard input, close the pipe,
//! and return its exit code and both streams.
//!
//! ## Why it exists
//!
//! A formatter that reads source text from standard input and writes the
//! formatted text to standard output cannot be reached through `Run`, which
//! closes standard input. Keeping the pipe here means the same process seam
//! owns both forms, and a verb still never spawns a program itself.
//!
//! ## What it refuses
//!
//! - A shell: the arguments are a list.
//! - An inherited stream: both output streams are captured whole.
//! - A non-zero exit as an error: only a program that will not start is.

use std::{
	io::Write,
	path::Path,
	process::Stdio,
};

use crate::Runtime::{
	Command::Output::Struct,
	Error::{Enum, Result::Type},
};

/// Run a program with `Input` on standard input and capture the result.
pub fn Fn(
	Program:&str,

	Args:&[&str],

	Cwd:&Path,

	Input:&str,
) -> Type<Struct> {
	let mut Child = std::process::Command::new(Program)
		.args(Args)
		.current_dir(Cwd)
		.stdin(Stdio::piped())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.map_err(|Cause| Enum::Command(format!("{}: {}", Program, Cause)))?;

	match Child.stdin.take() {
		Some(mut Stdin) => {
			Stdin.write_all(Input.as_bytes())?;
		},

		None => {},
	}

	let Done = Child.wait_with_output()?;

	Ok(Struct {
		Code:Done.status.code().unwrap_or(-1),

		Stdout:String::from_utf8_lossy(&Done.stdout).into_owned(),

		Stderr:String::from_utf8_lossy(&Done.stderr).into_owned(),
	})
}
