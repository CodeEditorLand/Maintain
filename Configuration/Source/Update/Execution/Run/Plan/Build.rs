//! # Update::Execution::Run::Plan::Build: Build the plan one intent decides over the manifests the policy allows.

/// Build the plan one intent decides over the manifests the policy allows.
pub(crate) fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::Struct,

	Ecosystem:Option<Kind::Enum>,

	Intent:Intent::Enum,
) -> Type<Plan::Struct> {
	let Targets = crate::Policy::Scope::Discover::Fn(LandRoot, Resolved)?;

	Plan::Run::Build::Fn(LandRoot, Resolved, &Targets, Ecosystem, Intent)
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
