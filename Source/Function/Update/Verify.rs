//=============================================================================//
// File Path: Element/Maintain/Source/Function/Update/Verify.rs
//=============================================================================//
// Module: Verify
//
// Brief Description: Run the policy's resolution check, under its deadline.
//
// WHY THIS EXISTS:
// ================
//
// A write that leaves the dependency graph unsolvable is worse than no
// write, and the cheap proof of a solvable graph is a resolution without a
// build. The policy names that command and the time it may take; this verb
// runs exactly that command, from the Land root, and reports what it said.
//
// The deadline is the point of the verb: a resolution check that hangs is a
// check a maintainer kills by hand, so the policy's timeout reaches the seam
// and the child is stopped when the time is up.
//
// WHAT IT REFUSES:
// ================
//
// - A command of its own: the check is `policy.verify.command`, never a
//   stronger or weaker one invented here.
// - An unbounded run: the policy's timeout is honoured or the run fails.
// - A silent skip: an empty command disables verification and says so.
// - A second spawn site: the command goes through `Function::Command`.
//=============================================================================//

use std::path::Path;

use crate::{
	Function::Command,
	Interface::{Error::{Error, Result}, Policy::Policy},
};

/// Run the policy's resolution check, or report that there is none.
pub fn Fn(Resolved:&Policy, LandRoot:&Path, DryRun:bool) -> Result<()> {
	if Resolved.Verify.Command.is_empty() {
		println!("\tnote\tno verify command in the policy");

		return Ok(());
	}

	println!("\t$ {}", Resolved.Verify.Command);

	if DryRun {
		return Ok(());
	}

	let Done = Command::Limit(
		"/bin/sh",
		&["-c", Resolved.Verify.Command.as_str()],
		LandRoot,
		Resolved.Verify.Timeout,
	)?;

	print!("{}{}", Done.Stdout, Done.Stderr);

	match Done.Code {
		0 => Ok(()),

		Code => Err(Error::Refused(format!(
			"verify exited {}",
			Code
		))),
	}
}
