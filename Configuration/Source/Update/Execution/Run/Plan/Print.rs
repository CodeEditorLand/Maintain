//! # Update::Execution::Run::Plan::Print: Print the plan one intent decides.

use std::path::Path;

use crate::{
	Manifest::Kind,
	Runtime::Error::Result::Type,
	Update::{
		Contract::Verb,
		Execution::{Apply, Show},
		Inventory::{Tool, Verify},
		Planning::{Plan, Plan::Model::Intent},
	},
};

/// Print the plan one intent decides.
pub(crate) fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::Struct,

	Ecosystem:Option<Kind::Enum>,

	Intent:Intent::Enum,
) -> Type<()> {
	Show::Fn(&crate::Update::Execution::Run::Plan::Build::Fn(LandRoot, Resolved, Ecosystem, Intent)?);

	Ok(())
}
