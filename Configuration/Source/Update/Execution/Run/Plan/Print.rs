//! # Update::Execution::Run::Plan::Print: Print the plan one intent decides.

/// Print the plan one intent decides.
pub(crate) fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::Struct,

	Ecosystem:Option<Kind::Enum>,

	Intent:Intent::Enum,
) -> Type<()> {
	Show::Fn(&crate::Update::Execution::Run::Plan::Build::Fn(
		LandRoot, Resolved, Ecosystem, Intent,
	)?);

	Ok(())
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
