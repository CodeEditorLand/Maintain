//! # Runtime::Command::Limit: run a program under a deadline
//!
//! ## Contract
//!
//! - `Fn(Program:&str, Args:&[&str], Cwd:&Path, Seconds:u64) -> Type<Struct>`:
//!   spawn `Program` with `Args` in `Cwd`, close standard input, capture stdout
//!   and stderr on two threads, and return the exit code and both streams; kill
//!   and reap the child after `Seconds` when `Seconds` is non-zero.
//! - `MUST` treat `Seconds == 0` as no deadline (mechanism: the early
//!   `Child.wait()` branch in `Wait`).
//! - `MUST` drain stdout and stderr concurrently so a child writing more than a
//!   pipe buffer cannot deadlock (mechanism: two `std::thread::spawn` readers).
//! - `MUST` kill and reap a child that passes the deadline and return
//!   `Err(Enum::Command)` naming the program and timeout (mechanism:
//!   `Child.kill()`, `Child.wait()` and `Result`).
//! - `MUST` return `Err(Enum::Command)` only when the program cannot be
//!   spawned, waiting fails or the deadline expires; a non-zero exit is
//!   returned as `Code` (mechanism: `Result` and `Output::Struct`).
//! - Refuses a shell: `Program` and `Args` are passed as a list (mechanism:
//!   `std::process::Command::args`).
//! - `MUST` resolve a bare `Program` with the host's executable suffixes and
//!   give the child a `PATH` that includes the resolved POSIX shell's
//!   directory (mechanism: `Resolve::Fn` and `Shell::Path`).
//!
//! ## Limits
//!
//! - Does not bound the captured output size; both streams are read into memory
//!   in full.
//! - Does not enforce a deadline when `Seconds` is zero.
//!
//! Implementation detail: `Wait` waits for the child and enforces the
//! deadline; `Drain` reads one captured stream to its end. Both are used by
//! `Fn` alone.

use std::{path::Path, process::Stdio};

use crate::Runtime::{
	Command::Output::Struct,
	Error::{Enum, Result::Type},
};

/// Run a program under a deadline and capture its exit code and streams.
///
/// # Errors
///
/// Returns `Enum::Command` when the program cannot be started, when waiting
/// for it fails, or when the deadline expires.
pub fn Fn(Program:&str, Args:&[&str], Cwd:&Path, Seconds:u64) -> Type<Struct> {

	let Resolved = crate::Runtime::Command::Resolve::Fn(Program);

	let mut Command = std::process::Command::new(&Resolved);

	Command
		.args(Args)
		.current_dir(Cwd)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped());

	if crate::Runtime::Shell::Present() {
		Command.env("PATH", crate::Runtime::Shell::Path(&[]));
	}

	let mut Child = Command
		.spawn()
		.map_err(|Cause| Enum::Command(format!("{}: {}", Resolved, Cause)))?;

	let OutStream = Child.stdout.take();

	let ErrStream = Child.stderr.take();

	let Reads = [
		std::thread::spawn(move || Drain(OutStream)),

		std::thread::spawn(move || Drain(ErrStream)),
	];

	let Done = Wait(&mut Child, &Resolved, Seconds);

	let [Stdout, Stderr] = Reads.map(|Each| M!(Each.join() |> Default));

	Ok(Struct { Code:Done?, Stderr, Stdout })
}

/// Wait for one child, killing it once the deadline passes; zero waits without
/// a deadline.
fn Wait(
	Child:&mut std::process::Child,

	Program:&str,

	Seconds:u64,
) -> Type<i32> {

	if Seconds == 0 {
		return Ok(Child
			.wait()
			.map_err(|Cause| Enum::Command(format!("{}: {}", Program, Cause)))?
			.code()
			.unwrap_or(-1));
	}

	let Deadline =
		std::time::Instant::now() + std::time::Duration::from_secs(Seconds);

	loop {
		match Child.try_wait() {
			Ok(Some(Status)) => return Ok(Status.code().unwrap_or(-1)),

			Ok(None) => {},

			Err(Cause) => {
				return Err(Enum::Command(format!("{}: {}", Program, Cause)));
			},
		}

		if std::time::Instant::now() >= Deadline {
			let _ = Child.kill();

			let _ = Child.wait();

			return Err(Enum::Command(format!(
				"{}: timed out after {}s",

				Program, Seconds
			)));
		}

		std::thread::sleep(std::time::Duration::from_millis(25));
	}
}

/// Read one captured stream to its end, ignoring read errors.
fn Drain<T:std::io::Read>(Stream:Option<T>) -> String {

	let mut Buffer = String::new();

	match Stream {
		Some(mut Each) => {
			let _ = Each.read_to_string(&mut Buffer);
		},

		None => {},
	}

	Buffer
}
