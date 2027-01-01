//! # Update::Planning::Plan::Run::Build::Plan::Rewrite: Plan every command the `latest` mode runs.

/// Plan every command the `latest` mode runs.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Targets:&[::Manifest::ManifestManifest],

	Ecosystem:Option<Kind::ManifestKindEnum>,

	Out:&mut PlanningPlanRow,
) {

	if Ecosystem::Keep::Fn(Kind::ManifestKindEnum::Cargo, Ecosystem) {
		for Target in
			crate::Update::Planning::Plan::Run::Build::Util::Owners::Fn(Targets)

		{
			Out.Actions.push(
				crate::Update::Planning::Plan::Run::Build::Plan::Upgrade::Fn(
					Resolved, Target,
				),
			);

			// `cargo upgrade` rewrites the manifest only. Without this
			// the lock file stays stale and a `--locked` build fails.
			Out.Actions.push(Action::ModelActionEnum::Command {
				Args:vec!["update".to_string()],
				CWD:Target.Directory.clone(),
				Ecosystem:Kind::ManifestKindEnum::Cargo,
				Label:"cargo update (lockfile)".to_string(),
				Program:"cargo".to_string(),
			});
		}
	}

	if !Ecosystem::Keep::Fn(Kind::ManifestKindEnum::NPM, Ecosystem) {
		return;
	}

	for Target in crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,

		Kind::ManifestKindEnum::NPM,
	) {
		let Parsed = matches!(NPM::Fn(&Target.Path), Ok(Some(_)));

		// A refused manifest is recorded once, by the write pass below,
		// so the command pass only asks whether it may run here.
		match Refuse::Fn(Resolved, Target, "*", Parsed) {
			Some(_) => continue,

			None => {
				Out.Actions.push(
					crate::Update::Planning::Plan::Run::Build::Plan::Ncu::Fn(
						Resolved, Target,
					),
				)
			},
		}
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Cargo,
	Kind,
	NPM,
};

use crate::Update::{
	Contract::Ecosystem,
	Planning::{
		Plan::{
			Model::Action,
			PlanningPlanRow,
		},
		Refuse,
	},
};
