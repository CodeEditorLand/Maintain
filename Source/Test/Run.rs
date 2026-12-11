//! # Test::Run: run the crate's tests, or check it, through cargo
//!
//! ## What this is
//!
//! One command line - `cargo test` or `cargo check` - sent through the
//! process seam from the Land root, with its two streams reprinted and a
//! non-zero exit reported as a refusal.
//!
//! ## Why it exists
//!
//! The maintenance pass changes manifests and source trees, and the cheap
//! proof that it did not break the crate is the crate's own suite. Running
//! it is not a maintenance decision of its own - it is a call to the
//! toolchain the tree already uses - so this module builds one command
//! line, sends it through the seam, and reports what it said.
//!
//! ## Status
//!
//! The runner is `cargo test` or `cargo check`, through `Runtime::Command`.
//! There is no in-process Rust test runner; the module retires when one
//! exists.
//!
//! ## What it refuses
//!
//! - A second spawn site: the command goes through the process seam.
//! - A hidden suite: the command is the crate's own `cargo test` or `cargo
//!   check`, never a list of tests this crate maintains.
//! - A silent pass: a non-zero exit is reported and the verb fails.
//! - A run in the wrong place: the command runs from the Land root, so the
//!   workspace it resolves is the tree the caller named.

use std::path::Path;

use crate::Runtime::Error::{Enum, Result::Type};

/// Run the crate's tests, or check it, from the Land root.
pub fn Fn(LandRoot:&Path, Check:bool, DryRun:bool) -> Type<()> {
	let Args:[&str; 1] = match Check {
		true => ["check"],

		false => ["test"],
	};

	println!("  run\tcargo {}\t{}", Args[0], LandRoot.display());

	if DryRun {
		return Ok(());
	}

	let Done = crate::Runtime::Command::Run::Fn("cargo", &Args, LandRoot)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => {
			Err(Enum::Refused(format!("cargo {} exited {}", Args[0], Code)))
		},
	}
}
