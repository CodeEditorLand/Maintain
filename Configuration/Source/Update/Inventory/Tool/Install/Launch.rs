//! # Update::Inventory::Tool::Install::Launch: Run one installer through the seam, or print it under `--DryRun`.

/// Run one installer through the seam, or print it under `--DryRun`.
pub(crate) fn Fn(
	Program:&str,

	Args:&[&str],

	CWD:&Path,

	Probe:&str,

	DryRun:bool,
) -> Type<bool> {
	println!("\t$ {} {}", Program, Args.join(" "));

	if DryRun {
		return Ok(Command::Has::Fn(Probe));
	}

	let Done = Command::Run::Fn(Program, Args, CWD)?;

	if Done.Code != 0 {
		println!("{}", Done.Stderr.trim());
	}

	Ok(Command::Has::Fn(Probe))
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Enum;
use ::Generator::Runtime::Error::Result::Type;
use crate::{
	Update::Inventory::Require::{Kind, Package, Status, Struct},
};
use ::Runtime::{
		Command,
		Pool,
	};
