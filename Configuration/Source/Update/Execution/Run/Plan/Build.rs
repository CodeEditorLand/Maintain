//! # Update::Execution::Run::Plan::Build: Build the plan one intent decides over the manifests the policy allows.

/// Build the plan one intent decides over the manifests the policy allows.
pub(crate) fn Fn(
	LandRoot:&Path,

	Resolved:&crate::Policy::MaintainPolicy,

	Ecosystem:Option<Kind::ManifestKindEnum>,

	Intent:Intent::ModelIntent,
) -> ErrorResultType<Plan::PlanningPlanRow> {

	let Targets = crate::Policy::Scope::Discover::Fn(LandRoot, Resolved)?;

	Plan::Run::Build::Fn(LandRoot, Resolved, &Targets, Ecosystem, Intent)
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;

use ::Manifest::Kind;

use crate::Update::Planning::{
	Plan,
	Plan::Model::Intent,
};
