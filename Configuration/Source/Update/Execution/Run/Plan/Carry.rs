//! # Update::Execution::Run::Plan::Carry: Print the plan one intent decides, then carry it out unless dry.

/// Print the plan one intent decides, then carry it out unless dry.
pub(crate) fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::Struct,

	Ecosystem:Option<Kind::Enum>,

	Intent:Intent::Enum,

	DryRun:bool,
) -> Type<()> {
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

use ::Generator::Runtime::Error::Result::Type;

use ::Manifest::Kind;
use crate::{
	Update::{
		Contract::Verb,
		Execution::{Apply, Show},
		Inventory::{Tool, Verify},
		Planning::{Plan, Plan::Model::Intent},
	},
};
