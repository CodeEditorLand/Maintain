//! # Update::Execution::Run::Plan::Carry: Print the plan one intent decides, then carry it out unless dry.

/// Print the plan one intent decides, then carry it out unless dry.
pub(crate) fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::MaintainPolicy,

	Ecosystem:Option<Kind::ManifestKindEnum>,

	Intent:Intent::ModelIntent,

	DryRun:bool,
) -> ErrorResultType<()> {

	let Decided = crate::Update::Execution::Run::Plan::Build::Fn(
		LandRoot, Resolved, Ecosystem, Intent,
	)?;

	Show::Fn(&Decided);

	match DryRun {
		true => Ok(()),

		false => {
			let _ = Apply::Fn(&Decided)?;

			Ok(())
		},
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Manifest::Kind;

use crate::Update::{
	Execution::{
		Apply,
		Show,
	},
	Planning::{
		Plan,
		Plan::Model::Intent,
	},
};
