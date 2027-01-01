//! # Update::Planning::Plan::Run::Build::Manifest::Cargo::Pinned: Plan only the writes Land performs itself, and refuse under `outdated`.

/// Plan only the writes Land performs itself, and refuse under `outdated`.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Targets:&[::Manifest::ManifestManifest],

	Ecosystem:Option<Kind::ManifestKindEnum>,

	LandRoot:&Path,

	mut Out:PlanningPlanRow,
) -> ErrorResultType<PlanningPlanRow> {

	if Resolved.Mode == Mode::PolicyModeEnum::Outdated {
		return Err(RuntimeErrorEnum::Refused(
			"pin: mode outdated writes nothing - the committed tree wins"
				.to_string(),
		));
	}

	crate::Update::Planning::Plan::Run::Build::Write::CargoSide::Fn(
		Resolved,

		Targets,

		&Lock::Fn(LandRoot)?,

		Ecosystem,

		true,

		&mut Out,
	);

	Out.Summary = "pin: write the registry pins and expand the unfinished \
	               ranges"
		.to_string();

	Ok(Out)
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::Manifest::{
	Cargo,
	Kind,
	Lock,
};

use crate::{
	Policy::Mode,
	Update::{
		Contract::Ecosystem,
		Planning::Plan::PlanningPlanRow,
	},
};
