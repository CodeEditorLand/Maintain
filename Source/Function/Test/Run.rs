//=============================================================================//
// File Path: Element/Maintain/Source/Function/Test/Run.rs
//=============================================================================//
// Module: Run
//
// Brief Description: Run the crate's tests, or check it, through cargo.
//
// WHY THIS EXISTS:
// ================
//
// Placeholder — no in-process Rust test runner exists; this wraps cargo.
//
// The maintenance pass changes manifests and source trees, and the cheap
// proof that it did not break the crate is the crate's own suite. Running
// it is not a maintenance decision of its own - it is a call to the
// toolchain the tree already uses - so this module builds one command line,
// sends it through the seam, and reports what it said.
//
// WHAT IT REFUSES:
// ================
//
// - A second spawn site: the command goes through `Function::Command`.
// - A hidden suite: the command is the crate's own `cargo test` or
//   `cargo check`, never a list of tests this crate maintains.
// - A silent pass: a non-zero exit is reported and the verb fails.
// - A run in the wrong place: the command runs from the Land root, so the
//   workspace it resolves is the tree the caller named.
//=============================================================================//

use std::path::Path;

use crate::{
	Function::Command,
	Interface::Error::{Error, Result},
};

/// Run the crate's tests, or check it, from the Land root.
pub fn Fn(LandRoot:&Path, Check:bool, DryRun:bool) -> Result<()> {
	let Args:[&str; 1] = match Check {
		true => ["check"],

		false => ["test"],
	};

	println!("  run\tcargo {}\t{}", Args[0], LandRoot.display());

	if DryRun {
		return Ok(());
	}

	let Done = Command::Run("cargo", &Args, LandRoot)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => Err(Error::Refused(format!(
			"cargo {} exited {}",
			Args[0], Code
		))),
	}
}
