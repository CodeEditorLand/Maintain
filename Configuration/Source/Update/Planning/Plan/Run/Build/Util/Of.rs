//! # Update::Planning::Plan::Run::Build::Util::Of: Every manifest of one ecosystem, in discovery order.

/// Every manifest of one ecosystem, in discovery order.
pub(crate) fn Fn(
	Targets:&[::Manifest::ManifestManifest],

	Ecosystem:Kind::ManifestKindEnum,
) -> Vec<&::Manifest::ManifestManifest> {

	Targets.iter().filter(|Target| Target.Kind == Ecosystem).collect()
}

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::Kind;

use crate::Update::{
	Contract::Ecosystem,
	Planning::Plan::PlanningPlanRow,
};
