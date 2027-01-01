//! # Update::Planning::Plan::Run::Build::Manifest::Ecosystem::Verify: Plan the resolution check that follows a rewrite.

/// Plan the resolution check that follows a rewrite.
pub(crate) fn Fn(
	Resolved:&crate::Policy::MaintainPolicy,

	Ecosystem:Option<Kind::ManifestKindEnum>,

	LandRoot:&Path,

	Out:&mut PlanningPlanRow,
) {

	if Resolved.Mode != Mode::PolicyModeEnum::Latest
		|| !Ecosystem::Keep::Fn(Kind::ManifestKindEnum::NPM, Ecosystem)

	{
		return;
	}

	if Resolved.Verify.Command.is_empty() {
		return;
	}

	Out.Actions.push(Action::ModelActionEnum::Command {
		Args:vec!["-c".to_string(), Resolved.Verify.Command.clone()],
		CWD:LandRoot.to_path_buf(),
		Ecosystem:Kind::ManifestKindEnum::NPM,
		Label:format!("verify: {}", Resolved.Verify.Command),
		Program:Shell_Program::Fn(),
	});
}

use std::path::Path;

use ::Generator::Runtime::Error::RuntimeErrorEnum;

use ::Runtime::Shell::Resolve::Program as Shell_Program;

use ::Manifest::{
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
