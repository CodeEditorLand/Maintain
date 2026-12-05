
//! # Runtime::Command::Stream: run a program that owns the console
//!
//! ## What this is
//!
//! The streaming seam: start one program with an explicit environment,
//! inherit both streams and standard input, and return its exit code.
//!
//! ## Why it exists
//!
//! The programs this seam starts are a development server and a nested
//! build: they write to the terminal and must keep it until they exit. The
//! environment is explicit because those programs are started with a merged
//! one, not the parent's.
//!
//! ## What it refuses
//!
//! - A captured stream: the console belongs to the child.
//! - An implicit environment: the caller states every variable it merges.
//! - A non-zero exit as an error: the code is returned as data.

use std::path::Path;
use std::process::Stdio;

use crate::Runtime::Error::{Enum, Result::Type};

/// Run a program that owns the console, and return its exit code.
pub fn Fn(
	Program:&str,
	Args:&[&str],
	Cwd:&Path,
	Environment:&[(&str, &str)],
) -> Type<i32> {
	let Status = std::process::Command::new(Program)
		.args(Args)
		.current_dir(Cwd)
		.envs(Environment.iter().copied())
		.stdout(Stdio::inherit())
		.stderr(Stdio::inherit())
		.status()
		.map_err(|Cause| {
			Enum::Command(format!("{}: {}", Program, Cause))
		})?;

	Ok(Status.code().unwrap_or(-1))
}
