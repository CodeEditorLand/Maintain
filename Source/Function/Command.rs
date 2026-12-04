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
// Implementation detail: `Run` is the seam for captured work; `Limit` is the
// same seam under the deadline a policy names; `Stream` is the seam for a
// program that owns the console; `Has` and `Version` are the two questions
// every verb asks before it calls either.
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

/// Run a program that owns the console, and return its exit code.
///
/// `Run` captures output because a verb reads it. This function inherits
/// both streams and standard input instead, because the programs it starts
/// are a development server and a nested build that write to the terminal
/// and must keep it until they exit. The environment is explicit because
/// these programs are started with a merged one.
pub fn Stream(
	Program:&str,
	Args:&[&str],
	Cwd:&Path,
	Environment:&[(&str, &str)],
) -> Result<i32> {
	let Status = std::process::Command::new(Program)
		.args(Args)
		.current_dir(Cwd)
		.envs(Environment.iter().copied())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.status()
		.map_err(|Cause| {
			Error::Command(format!("{}: {}", Program, Cause))
		})?;

	Ok(Status.code().unwrap_or(-1))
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

/// Run a program under a deadline and capture its exit code and streams.
///
/// `Run` waits for a program that is expected to finish. This is the same
/// seam with the deadline the policy names: the child is killed once the
/// time is up, so a resolution check cannot hang a maintenance pass. A
/// deadline of zero means no deadline at all, which is what a verb asks for
/// when the policy names no time.
pub fn Limit(
	Program:&str,
	Args:&[&str],
	Cwd:&Path,
	Seconds:u64,
) -> Result<Output> {
	let mut Child = std::process::Command::new(Program)
		.args(Args)
		.current_dir(Cwd)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.map_err(|Cause| {
			Error::Command(format!("{}: {}", Program, Cause))
		})?;

	let OutStream = Child.stdout.take();
	let ErrStream = Child.stderr.take();

	let Reads = [
		std::thread::spawn(move || Drain(OutStream)),
		std::thread::spawn(move || Drain(ErrStream)),
	];

	let Done = Wait(&mut Child, Program, Seconds);

	let [Stdout, Stderr] = Reads.map(|Each| Each.join().unwrap_or_default());

	Ok(Output {
		Code: Done?,
		Stdout,
		Stderr,
	})
}

/// Wait for one child, killing it once the deadline passes.
fn Wait(
	Child:&mut std::process::Child,
	Program:&str,
	Seconds:u64,
) -> Result<i32> {
	if Seconds == 0 {
		let Status = Child.wait().map_err(|Cause| {
			Error::Command(format!("{}: {}", Program, Cause))
		})?;

		return Ok(Status.code().unwrap_or(-1));
	}

	let Deadline =
		std::time::Instant::now() + std::time::Duration::from_secs(Seconds);

	loop {
		match Child.try_wait() {
			Ok(Some(Status)) => return Ok(Status.code().unwrap_or(-1)),

			Ok(None) => {}

			Err(Cause) => {
				return Err(Error::Command(format!(
					"{}: {}",
					Program, Cause
				)))
			}
		}

		if std::time::Instant::now() >= Deadline {
			let _ = Child.kill();
			let _ = Child.wait();

			return Err(Error::Command(format!(
				"{}: timed out after {}s",
				Program, Seconds
			)));
		}

		std::thread::sleep(std::time::Duration::from_millis(25));
	}
}

/// Read one captured stream to its end.
fn Drain<T: std::io::Read>(Stream:Option<T>) -> String {
	let mut Buffer = String::new();

	match Stream {
		Some(mut Each) => {
			let _ = Each.read_to_string(&mut Buffer);
		}

		None => {}
	}

	Buffer
}
