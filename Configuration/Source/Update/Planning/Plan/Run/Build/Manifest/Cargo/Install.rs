//! # Update::Planning::Plan::Run::Build::Manifest::Cargo::Install: Plan the install the committed tree or the manifests decide.

/// Plan the install the committed tree or the manifests decide.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Targets:&[::Manifest::ManifestManifest],

	Ecosystem:Option<Kind::ManifestKindEnum>,

	LandRoot:&Path,

	mut Out:PlanningPlanRow,
) -> PlanningPlanRow {

	let Frozen = Resolved.Mode == Mode::PolicyModeEnum::Outdated;

	if Ecosystem::Keep::Fn(Kind::ManifestKindEnum::NPM, Ecosystem) {
		let Args = match Frozen {
			true => {
				vec!["install".to_string(), "--frozen-lockfile".to_string()]
			},

			false => vec!["install".to_string()],
		};

		Out.Actions.push(Action::ModelActionEnum::Command {
			Label:format!("pnpm {}", Args.join(" ")),
			Args,
			CWD:LandRoot.to_path_buf(),
			Ecosystem:Kind::ManifestKindEnum::NPM,
			Program:"pnpm".to_string(),
		});
	}

	if Ecosystem::Keep::Fn(Kind::ManifestKindEnum::Cargo, Ecosystem)

		&& !crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
			Targets,

			Kind::ManifestKindEnum::Cargo,
		)
		.is_empty()

	{
		let Args = match Frozen {
			true => vec!["fetch".to_string(), "--locked".to_string()],

			false => vec!["fetch".to_string()],
		};

		Out.Actions.push(Action::ModelActionEnum::Command {
			Label:format!("cargo {}", Args.join(" ")),
			Args,
			CWD:LandRoot.to_path_buf(),
			Ecosystem:Kind::ManifestKindEnum::Cargo,
			Program:"cargo".to_string(),
		});
	}

	Out.Summary = match Frozen {
		true => {
			"install the committed tree exactly (frozen lockfiles)".to_string()
		},

		false => "install what the manifests declare".to_string(),
	};

	Out
}

use std::path::Path;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Cargo,
	Kind,
	NPM,
};

use crate::{
	Policy::Mode,
	Update::{
		Contract::Ecosystem,
		Planning::Plan::{
			Model::Action,
			PlanningPlanRow,
		},
	},
};
