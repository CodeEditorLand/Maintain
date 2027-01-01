//! # Update::Planning::Plan::Run::Build::Util::Record: Record the refusal a write raises, if any, and report whether it did.

/// Record the refusal a write raises, if any, and report whether it did.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Target:&::Manifest::ManifestManifest,

	Name:&str,

	Parsed:bool,

	Out:&mut PlanningPlanRow,
) -> bool {

	match Refuse::Fn(Resolved, Target, Name, Parsed) {
		Some(Refusal) => {
			Out.Refusals.push(Refusal);

			true
		},

		None => false,
	}
}

use ::Manifest::Kind;

use crate::Update::Planning::{
	Plan::PlanningPlanRow,
	Refuse,
};
