//! # Update::Planning::Plan::Run::Build::Util::Owners: Every Cargo manifest that owns a workspace, in discovery order.

/// Every Cargo manifest that owns a workspace, in discovery order.
pub(crate) fn Fn(
	Targets:&[::Manifest::ManifestManifest],
) -> Vec<&::Manifest::ManifestManifest> {

	crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,

		Kind::ManifestKindEnum::Cargo,
	)
	.into_iter()
	.filter(|Target| Workspace::Fn(&Target.Path))
	.collect()
}

use std::path::Path;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Cargo,
	Kind,
};

use crate::Update::Planning::{
	Plan::PlanningPlanRow,
	Workspace,
};
