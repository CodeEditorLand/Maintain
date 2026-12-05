
//! # Runtime::Command::Version: the first line of a program's version
//!
//! ## What this is
//!
//! Runs `Program` with `Args` and returns the first line of its standard
//! output, trimmed, or an empty string.
//!
//! ## Why it exists
//!
//! Every verb that reports a toolchain prints the same shape, so the shape
//! is decided once. An empty answer means the program is missing or failed,
//! which is a reportable fact rather than an error.
//!
//! ## What it refuses
//!
//! - A parse: the first line is reported, not interpreted.
//! - An error: a missing program yields an empty string.
//! - A second working directory: the current directory is used.

use std::path::PathBuf;

/// Report the first line of a program's version output, or an empty string.
pub fn Fn(Program:&str, Args:&[&str]) -> String {
	let Cwd = match std::env::current_dir() {
		Ok(Cwd) => Cwd,

		Err(_) => PathBuf::from("."),
	};

	match crate::Runtime::Command::Run::Fn(Program, Args, &Cwd) {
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
