//! # Update::Planning::Plan::Run::Build::Manifest::Ecosystem::Python: plan the Python half: a `uv lock --upgrade` command or a report-only note

/// Plan the Python half: a `uv lock --upgrade` command or a report-only
/// note.
pub(crate) fn Fn(
	Resolved: &crate::Policy::MaintainPolicy,

	Targets: &[::Manifest::ManifestManifest],

	Ecosystem: Option<Kind::ManifestKindEnum>,

	LandRoot: &Path,

	Out: &mut PlanningPlanRow,
) {
	if !Ecosystem::Keep::Fn(Kind::ManifestKindEnum::Python, Ecosystem) {
		return;
	}

	if Resolved.Python.Manager == "uv" {
		Out.Actions.push(Action::ModelActionEnum::Command {
			Args: vec!["lock".to_string(), "--upgrade".to_string()],
			CWD: LandRoot.to_path_buf(),
			Ecosystem: Kind::ManifestKindEnum::Python,
			Label: "uv lock --upgrade".to_string(),
			Program: "uv".to_string(),
		});

		return;
	}

	if crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,
		Kind::ManifestKindEnum::Python,
	)
	.is_empty()
	{
		return;
	}

	Out.Notes.push(Note::ModelNote {
		Text: concat!(
			"python: requirements.txt has no lockfile - ",
			"report only (set Policy.python.manager)"
		)
		.to_string(),
	});
}

use std::path::Path;

use ::Generator::Runtime::Error::RuntimeErrorEnum;
use ::Manifest::Kind;

use crate::Update::{
	Contract::Ecosystem,
	Planning::Plan::{
		Model::{Action, Note},
		PlanningPlanRow,
	},
};
