//! # Update::Execution::Run::Plan::Print: Print the plan one intent decides.

/// Print the plan one intent decides.
pub(crate) fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::MaintainPolicy,

	Ecosystem:Option<Kind::ManifestKindEnum>,

	Intent:Intent::ModelIntent,
) -> ErrorResultType<()> {

	Show::Fn(&crate::Update::Execution::Run::Plan::Build::Fn(
		LandRoot, Resolved, Ecosystem, Intent,
	)?);

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Manifest::Kind;

use crate::Update::{
	Execution::Show,
	Planning::{
		Plan,
		Plan::Model::Intent,
	},
};
