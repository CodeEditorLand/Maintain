
//! # Runtime::Command::Limit: run a program under a deadline
//!
//! ## What this is
//!
//! The captured seam with a deadline the policy names: the child is killed
//! once the time is up, so a resolution check cannot hang a maintenance
//! pass.
//!
//! ## Why it exists
//!
//! A verification command that never returns is worse than one that fails,
//! because nothing downstream can report it. The deadline turns a hang into
//! an error the verb can print.
//!
//! ## What it refuses
//!
//! - An unbounded wait: a deadline of zero means no deadline, which is a
//!   decision the caller states, not a default.
//! - A deadlock: both streams are drained on their own threads while the
//!   child runs.
//! - A leaked child: a timed-out child is killed and reaped.
//!
//! Implementation detail: `Wait` waits for the child and enforces the
//! deadline; `Drain` reads one captured stream to its end. Both are used by
//! `Fn` alone.

use std::path::Path;
use std::process::Stdio;

use crate::Runtime::Command::Output::Struct;
use crate::Runtime::Error::{Enum, Result::Type};

/// Run a program under a deadline and capture its exit code and streams.
pub fn Fn(
	Program:&str,
	Args:&[&str],
	Cwd:&Path,
	Seconds:u64,
) -> Type<Struct> {
	let mut Child = std::process::Command::new(Program)
		.args(Args)
		.current_dir(Cwd)
		.stdin(Stdio::null())
		.stdout(Stdio::piped())
		.stderr(Stdio::piped())
		.spawn()
		.map_err(|Cause| {
			Enum::Command(format!("{}: {}", Program, Cause))
		})?;

	let OutStream = Child.stdout.take();

	let ErrStream = Child.stderr.take();

	let Reads = [
		std::thread::spawn(move || Drain(OutStream)),
		std::thread::spawn(move || Drain(ErrStream)),
	];

	let Done = Wait(&mut Child, Program, Seconds);

	let [Stdout, Stderr] = Reads.map(|Each| Each.join().unwrap_or_default());

	Ok(Struct {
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
) -> Type<i32> {
	if Seconds == 0 {
		let Status = Child.wait().map_err(|Cause| {
			Enum::Command(format!("{}: {}", Program, Cause))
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
				return Err(Enum::Command(format!(
					"{}: {}",
					Program, Cause
				)))
			}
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
