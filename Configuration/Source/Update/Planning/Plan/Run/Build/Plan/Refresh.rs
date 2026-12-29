//! # Update::Planning::Plan::Run::Build::Plan::Refresh: Plan the lock file refresh the `defined` mode allows.

/// Plan the lock file refresh the `defined` mode allows.
pub(crate) fn Fn(
	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	Out:&mut Struct,
) {
	if !Ecosystem::Keep::Fn(Kind::Enum::Cargo, Ecosystem) {
		return;
	}

	for Target in
		crate::Update::Planning::Plan::Run::Build::Util::Owners::Fn(Targets)
	{
		Out.Actions.push(Action::Enum::Command {
			Args:vec!["update".to_string()],
			CWD:Target.Directory.clone(),
			Ecosystem:Kind::Enum::Cargo,
			Label:"cargo update (within declared ranges)".to_string(),
			Program:"cargo".to_string(),
		});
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
