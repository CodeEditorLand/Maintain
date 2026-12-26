//! # Runtime::Command::Limit::Fn: run a program under a deadline and capture its result

/// Run a program under a deadline and capture its exit code and streams.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started, when waiting
/// for it fails, or when the deadline expires.
pub fn Fn(Program:&str, Args:&[&str], Cwd:&Path, Seconds:u64) -> Type<Struct> {

	let Resolved = crate::Runtime::Command::Resolve::Fn::Fn(Program);

	let mut Command = std::process::Command::new(&Resolved);

	Command
		.args(Args)
		.current_dir(Cwd)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());

	if crate::Runtime::Shell::Resolve::Present::Fn() {
		Command.env("PATH", crate::Runtime::Shell::Environment::Path::Fn(&[]));
	}

	let mut Child = Command
		.spawn()
		.map_err(|Cause| Enum::Command(format!("{}: {}", Resolved, Cause)))?;

	let OutStream = Child.stdout.take();

	let ErrStream = Child.stderr.take();

	let Reads = [
		std::thread::spawn(move || super::Drain::Fn(OutStream)),

		std::thread::spawn(move || super::Drain::Fn(ErrStream)),
	];

	let Done = super::Wait::Fn(&mut Child, &Resolved, Seconds);

	let [Stdout, Stderr] = Reads.map(|Each| M!(Each.join() |> Default));

	Ok(Struct { Code:Done?, Stderr, Stdout })
}

use std::{path::Path, process::Stdio};

use crate::Runtime::{
	Command::Output::Struct,
	Error::{Enum, Result::Type},
};
