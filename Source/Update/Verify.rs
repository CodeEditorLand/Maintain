
//! # Update::Verify: run the policy's resolution check
//!
//! ## What this is
//!
//! The `Verify` operation: the policy's resolution command, run from the
//! Land root under the policy's deadline, with its output reported.
//!
//! ## Why it exists
//!
//! A write that leaves the dependency graph unsolvable is worse than no
//! write, and the cheap proof of a solvable graph is a resolution without a
//! build. The policy names that command and the time it may take; this
//! operation runs exactly that command, from the Land root, and reports what
//! it said.
//!
//! The deadline is the point of the operation: a resolution check that hangs
//! is a check a maintainer kills by hand, so the policy's timeout reaches the
//! seam and the child is stopped when the time is up.
//!
//! ## What it refuses
//!
//! - A command of its own: the check is `policy.verify.command`, never a
//!   stronger or weaker one invented here.
//! - An unbounded run: the policy's timeout is honoured or the run fails.
//! - A silent skip: an empty command disables verification and says so.
//! - A second spawn site: the command goes through `Runtime::Command`.

use std::path::Path;

use crate::Runtime::Command;
use crate::Runtime::Error::{Enum, Result::Type};

/// Run the policy's resolution check, or report that there is none.
pub fn Fn(
	Resolved:&crate::Policy::Struct,
	LandRoot:&Path,
	DryRun:bool,
) -> Type<()> {
	if Resolved.Verify.Command.is_empty() {
		println!("\tnote\tno verify command in the policy");

		return Ok(());
	}

	println!("\t$ {}", Resolved.Verify.Command);

	if DryRun {
		return Ok(());
	}

	let Done = Command::Limit::Fn(
		"/bin/sh",
		&["-c", Resolved.Verify.Command.as_str()],
		LandRoot,
		Resolved.Verify.Timeout,
	)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => Err(Enum::Refused(format!("verify exited {}", Code))),
	}
}
