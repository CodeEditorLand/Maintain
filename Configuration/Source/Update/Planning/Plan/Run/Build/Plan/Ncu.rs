//! # Update::Planning::Plan::Run::Build::Plan::Ncu: The one command that asks npm to move every package.

/// The one command that asks npm to move every package.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Target:&::Manifest::ManifestManifest,
) -> Action::ModelActionEnum {

	let mut Args:Vec<String> = vec![
		"-u".to_string(),

		"--packageFile".to_string(),

		Target.Path.display().to_string(),

		"--dep".to_string(),

		Resolved.NPM.DepGroups.join(","),

		"--concurrency".to_string(),

		Resolved.NPM.Concurrency.to_string(),

		"--target".to_string(),

		Resolved.NPM.Target.clone(),
	];

	if !Resolved.NPM.Reject.is_empty() {
		Args.push("--reject".to_string());

		Args.push(Resolved.NPM.Reject.join(","));
	}

	Action::ModelActionEnum::Command {
		Args,

		CWD:Target.Directory.clone(),

		Ecosystem:Kind::ManifestKindEnum::NPM,

		Label:format!("ncu {}", Target.Scope),

		Program:"ncu".to_string(),
	}
}

use std::path::Path;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Manifest::{
	Kind,
	NPM,
};

use crate::Update::{
	Contract::Ecosystem,
	Planning::Plan::{
		Model::Action,
		PlanningPlanRow,
	},
};
