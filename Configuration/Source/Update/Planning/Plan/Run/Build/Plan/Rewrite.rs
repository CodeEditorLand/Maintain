//! # Update::Planning::Plan::Run::Build::Plan::Rewrite: Plan every command the `latest` mode runs.

/// Plan every command the `latest` mode runs.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	Out:&mut Struct,
) {
	if Ecosystem::Keep::Fn(Kind::Enum::Cargo, Ecosystem) {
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
			Out.Actions.push(Action::Enum::Command {
				Args:vec!["update".to_string()],
				CWD:Target.Directory.clone(),
				Ecosystem:Kind::Enum::Cargo,
				Label:"cargo update (lockfile)".to_string(),
				Program:"cargo".to_string(),
			});
		}
	}

	if !Ecosystem::Keep::Fn(Kind::Enum::NPM, Ecosystem) {
		return;
	}

	for Target in crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,
		Kind::Enum::NPM,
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
