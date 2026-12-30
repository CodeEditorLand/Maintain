//! # Update::Planning::Plan::Run::Build::Manifest::Cargo::Install: Plan the install the committed tree or the manifests decide.

/// Plan the install the committed tree or the manifests decide.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	LandRoot:&Path,

	mut Out:Struct,
) -> Struct {
	let Frozen = Resolved.Mode == Mode::Enum::Outdated;

	if Ecosystem::Keep::Fn(Kind::Enum::NPM, Ecosystem) {
		let Args = match Frozen {
			true => {
				vec!["install".to_string(), "--frozen-lockfile".to_string()]
			},

			false => vec!["install".to_string()],
		};

		Out.Actions.push(Action::Enum::Command {
			Label:format!("pnpm {}", Args.join(" ")),
			Args,
			CWD:LandRoot.to_path_buf(),
			Ecosystem:Kind::Enum::NPM,
			Program:"pnpm".to_string(),
		});
	}

	if Ecosystem::Keep::Fn(Kind::Enum::Cargo, Ecosystem)
		&& !crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
			Targets,
			Kind::Enum::Cargo,
		)
		.is_empty()
	{
		let Args = match Frozen {
			true => vec!["fetch".to_string(), "--locked".to_string()],

			false => vec!["fetch".to_string()],
		};

		Out.Actions.push(Action::Enum::Command {
			Label:format!("cargo {}", Args.join(" ")),
			Args,
			CWD:LandRoot.to_path_buf(),
			Ecosystem:Kind::Enum::Cargo,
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
