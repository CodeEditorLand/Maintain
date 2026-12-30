//! # Update::Execution::Apply::Carry::Run: Run one command and record what it did, or that it stopped the run.

/// Run one command and record what it did, or that it stopped the run.
pub(crate) fn Fn(
	Label:&str,

	Program:&str,

	Args:&[String],

	CWD:&Path,

	Out:&mut Outcome::Struct,
) -> Type<bool> {
	let Borrowed:Vec<&str> = Args.iter().map(|Each| Each.as_str()).collect();

	let Done = ::Runtime::Command::Run::Fn(Program, &Borrowed, CWD)?;

	if Done.Code == 0 {
		println!("  $ {}", Label);

		Out.Ran.push(Label.to_string());

		return Ok(true);
	}

	println!("  ! {} exited {}", Label, Done.Code);

	crate::Update::Execution::Apply::Carry::Tail::Fn(&Done);

	Out.Failed = Some(Label.to_string());

	Ok(false)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
use ::Runtime::Command::Output;

use ::Manifest::{Cargo, Kind, NPM};
use crate::{
	Update::Planning::Plan::{Model::Action, Run::Outcome, Struct},
};
