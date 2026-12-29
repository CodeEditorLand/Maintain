//! # Update::Planning::Plan::Run::Build::Manifest::Ecosystem::Python: Plan the Python half: a `uv lock --upgrade` command or a report-only

/// Plan the Python half: a `uv lock --upgrade` command or a report-only
/// note.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	LandRoot:&Path,

	Out:&mut Struct,
) {
	if !Ecosystem::Keep::Fn(Kind::Enum::Python, Ecosystem) {
		return;
	}

	if Resolved.Python.Manager == "uv" {
		Out.Actions.push(Action::Enum::Command {
			Args:vec!["lock".to_string(), "--upgrade".to_string()],
			CWD:LandRoot.to_path_buf(),
			Ecosystem:Kind::Enum::Python,
			Label:"uv lock --upgrade".to_string(),
			Program:"uv".to_string(),
		});

		return;
	}

	if crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,
		Kind::Enum::Python,
	)
	.is_empty()
	{
		return;
	}

	Out.Notes.push(Note::Struct {
		Text:concat!(
			"python: requirements.txt has no lockfile - ",
			"report only (set Policy.python.manager)"
		)
		.to_string(),
	});
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Manifest::{Bare, Cargo, Kind, Lock, NPM},
	Policy::Mode,
	Update::{
		Contract::Ecosystem,
		Planning::{
			Plan::{
				Model::{Action, Intent, Note},
				Struct,
			},
			Refuse,
			Workspace,
		},
	},
};
