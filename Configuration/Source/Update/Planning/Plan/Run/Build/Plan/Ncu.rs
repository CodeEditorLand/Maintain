//! # Update::Planning::Plan::Run::Build::Plan::Ncu: The one command that asks npm to move every package.

/// The one command that asks npm to move every package.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Target:&::Manifest::Struct,
) -> Action::Enum {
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

	Action::Enum::Command {
		Args,

		CWD:Target.Directory.clone(),

		Ecosystem:Kind::Enum::NPM,

		Label:format!("ncu {}", Target.Scope),

		Program:"ncu".to_string(),
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Enum, Result::Type};

use ::Manifest::{Bare, Cargo, Kind, Lock, NPM};
use crate::{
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
