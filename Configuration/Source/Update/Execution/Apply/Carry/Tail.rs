//! # Update::Execution::Apply::Carry::Tail: Print the last lines a failing program wrote.

use std::path::Path;

use crate::{
	Manifest::{Cargo, Kind, NPM},
	Runtime::{Command::Output, Error::Result::Type},
	Update::Planning::Plan::{Model::Action, Run::Outcome, Struct},
};

/// Print the last lines a failing program wrote.
pub(crate) fn Fn(Done:&Output::Struct) {
	let Lines:Vec<&str> =
		Done.Stdout.lines().chain(Done.Stderr.lines()).collect();

	let Skip = Lines.len().saturating_sub(20);

	for Each in &Lines[Skip..] {
		println!("{}", Each);
	}
}
