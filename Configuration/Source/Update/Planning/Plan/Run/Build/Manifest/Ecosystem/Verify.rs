//! # Update::Planning::Plan::Run::Build::Manifest::Ecosystem::Verify: Plan the resolution check that follows a rewrite.

/// Plan the resolution check that follows a rewrite.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Ecosystem:Option<Kind::Enum>,

	LandRoot:&Path,

	Out:&mut Struct,
) {
	if Resolved.Mode != Mode::Enum::Latest
		|| !Ecosystem::Keep::Fn(Kind::Enum::NPM, Ecosystem)
	{
		return;
	}

	if Resolved.Verify.Command.is_empty() {
		return;
	}

	Out.Actions.push(Action::Enum::Command {
		Args:vec!["-c".to_string(), Resolved.Verify.Command.clone()],
		CWD:LandRoot.to_path_buf(),
		Ecosystem:Kind::Enum::NPM,
		Label:format!("verify: {}", Resolved.Verify.Command),
		Program:Shell_Program::Fn(),
	});
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Enum, Result::Type};
use ::Runtime::Shell::Resolve::Program as Shell_Program;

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
