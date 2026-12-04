//=============================================================================//
// File Path: Element/Maintain/Source/Function/Command.rs
//=============================================================================//
// Module: Command
//
// Brief Description: Run an external program: the one seam that spawns.
//
// WHY THIS EXISTS:
// ================
//
// Land drives cargo, pnpm, ncu, git and a few other programs, and every one
// of them needs the same four decisions: which program, which arguments,
// which directory, and what to do with the result. Making that one module
// means a verb cannot pick its own working directory, cannot forget to
// capture a stream, and cannot start a process behind a test's back.
//
// This is the only file in the crate that may spawn a process. Every
// external binary in every verb goes through `Run`, so the seam is a
// single place to instrument, stub or audit.
//
// WHAT IT REFUSES:
// ================
//
// - A shell: the program and its arguments are passed as a list, so no
//   argument is ever re-parsed by a shell.
// - Inheritance: both streams are captured and standard input is closed,
//   so a verb cannot block on a prompt.
// - An error for a non-zero exit: the code is returned as data. Only a
//   program that could not be started is an error.
//
// Implementation detail: `Run` is the seam; `Has` and `Version` are the
// two questions every verb asks before it calls `Run`.
//=============================================================================//

use std::path::{Path, PathBuf};
use std::process::Stdio;

use crate::Interface::{
	Command::Output,
	Error::{Error, Result},
};

/// Run a program to completion and capture its exit code and streams.
pub fn Run(Program:&str, Args:&[&str], Cwd:&Path) -> Result<Output> {
	let Done = std::process::Command::new(Program)
		.args(Args)
		.current_dir(Cwd)
		.stdin(Stdio::null())
		.output()
		.map_err(|Cause| {
			Error::Command(format!("{}: {}", Program, Cause))
		})?;

	Ok(Output {
		Code: Done.status.code().unwrap_or(-1),
		Stdout: String::from_utf8_lossy(&Done.stdout).into_owned(),
		Stderr: String::from_utf8_lossy(&Done.stderr).into_owned(),
	})
}

/// Report whether a program can be found on the search path.
pub fn Has(Program:&str) -> bool {
	let Paths = match std::env::var_os("PATH") {
		Some(Paths) => Paths,
		None => return false,
	};

	std::env::split_paths(&Paths)
		.any(|Directory| Directory.join(Program).is_file())
}

/// Report the first line of a program's version output, or an empty string.
pub fn Version(Program:&str, Args:&[&str]) -> String {
	let Cwd = match std::env::current_dir() {
		Ok(Cwd) => Cwd,
		Err(_) => PathBuf::from("."),
	};

	match Run(Program, Args, &Cwd) {
		Ok(Done) if Done.Code == 0 => Done
			.Stdout
			.lines()
			.next()
			.unwrap_or("")
			.trim()
			.to_string(),
		_ => String::new(),
	}
}
