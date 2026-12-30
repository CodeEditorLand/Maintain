//! # Update::Execution::Apply::Carry::Report: Print what the run did, and what it could not.

/// Print what the run did, and what it could not.
pub(crate) fn Fn(Out:&Outcome::Struct) {
	let Failed = match &Out.Failed {
		Some(Label) => Label.as_str(),

		None => "none",
	};

	println!(
		"ran {}\twritten {}\tskipped {}\tfailed {}",
		Out.Ran.len(),
		Out.Written.len(),
		Out.Skipped.len(),
		Failed
	);

	for Each in &Out.Skipped {
		println!("  skipped\t{}", Each);
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
use ::Runtime::Command::Output;

use ::Manifest::{Cargo, Kind, NPM};
use crate::{
	Update::Planning::Plan::{Model::Action, Run::Outcome, Struct},
};
