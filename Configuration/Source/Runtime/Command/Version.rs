//! # Runtime::Command::Version: the first line of a program's version
//!
//! ## Contract
//!
//! - `Fn(Program:&str, Args:&[&str]) -> String`: run `Program` with `Args` in
//!   the current directory and return the first line of its standard output,
//!   trimmed, or an empty string when it fails or exits non-zero.
//! - `MUST` fall back to `.` when the current directory cannot be read
//!   (mechanism: `Take_Ok_Or`).
//! - `MUST` return an empty string for a spawn failure, a non-zero exit or
//!   empty stdout (mechanism: the `match` arms and `unwrap_or("")`).
//! - Refuses to parse or validate version text: it returns the first line
//!   trimmed (mechanism: `lines().next()` and `trim`).
//!
//! ## Limits
//!
//! - Does not report the failure cause; a missing program and a failing program
//!   both yield an empty string.
//! - Does not pass a custom working directory.
//! - Does not enforce a deadline (delegates to `Run::Fn`, which has none).

/// Report the first line of a program's version output, or an empty string.
pub fn Fn(Program:&str, Args:&[&str]) -> String {

	let Cwd =
		M!(Take_Ok_Or(std::env::current_dir(), Cwd, _, PathBuf::from(".")));

	match crate::Runtime::Command::Run::Fn(Program, Args, &Cwd) {
		Ok(Done) if Done.Code == 0 => {
			Done.Stdout.lines().next().unwrap_or("").trim().to_string()
		},

		_ => String::new(),
	}
}

use std::path::PathBuf;
