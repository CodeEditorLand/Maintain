//! # Update::Execution::Apply::Carry::Tail: Print the last lines a failing program wrote.

/// Print the last lines a failing program wrote.
pub(crate) fn Fn(Done:&Output::Struct) {
	let Lines:Vec<&str> =
		Done.Stdout.lines().chain(Done.Stderr.lines()).collect();

	let Skip = Lines.len().saturating_sub(20);

	for Each in &Lines[Skip..] {
		println!("{}", Each);
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
use ::Runtime::Command::Output;

use ::Manifest::{Cargo, Kind, NPM};
use crate::{
	Update::Planning::Plan::{Model::Action, Run::Outcome, Struct},
};
