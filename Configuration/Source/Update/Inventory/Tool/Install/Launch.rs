//! # Update::Inventory::Tool::Install::Launch: Run one installer through the seam, or print it under `--DryRun`.

/// Run one installer through the seam, or print it under `--DryRun`.
pub(crate) fn Fn(
	Program:&str,

	Args:&[&str],

	Cwd:&Path,

	Probe:&str,

	DryRun:bool,
) -> Type<bool> {

	println!("\t$ {} {}", Program, Args.join(" "));

	if DryRun {
		return Ok(Command::Has::Fn(Probe));
	}

	let Done = Command::Run::Fn(Program, Args, Cwd)?;

	if Done.Code != 0 {
		println!("{}", Done.Stderr.trim());
	}

	Ok(Command::Has::Fn(Probe))
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::{
	Runtime::{
		Command,
		Error::{Enum, Result::Type},
		Pool,
	},
	Update::Inventory::Require::{Kind, Package, Status, Struct},
};
