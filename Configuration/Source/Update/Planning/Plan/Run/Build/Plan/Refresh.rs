//! # Update::Planning::Plan::Run::Build::Plan::Refresh: Plan the lock file refresh the `defined` mode allows.

/// Plan the lock file refresh the `defined` mode allows.
pub(crate) fn Fn(
	Targets:&[::Manifest::ManifestManifest],

	Ecosystem:Option<Kind::ManifestKindEnum>,

	Out:&mut PlanningPlanRow,
) {

	if !Ecosystem::Keep::Fn(Kind::ManifestKindEnum::Cargo, Ecosystem) {
		return;
	}

	for Target in
		crate::Update::Planning::Plan::Run::Build::Util::Owners::Fn(Targets)

	{
		Out.Actions.push(Action::ModelActionEnum::Command {
			Args:vec!["update".to_string()],
			CWD:Target.Directory.clone(),
			Ecosystem:Kind::ManifestKindEnum::Cargo,
			Label:"cargo update (within declared ranges)".to_string(),
			Program:"cargo".to_string(),
		});
	}
}

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Cargo,
	Kind,
};

use crate::Update::{
	Contract::Ecosystem,
	Planning::Plan::{
		Model::Action,
		PlanningPlanRow,
	},
};
