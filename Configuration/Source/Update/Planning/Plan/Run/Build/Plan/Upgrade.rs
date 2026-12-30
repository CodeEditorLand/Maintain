//! # Update::Planning::Plan::Run::Build::Plan::Upgrade: The one command that asks Cargo to move every dependency.

/// The one command that asks Cargo to move every dependency.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Target:&::Manifest::Struct,
) -> Action::Enum {
	let mut Args:Vec<String> = vec!["upgrade".to_string()];

	if Resolved.Cargo.Incompatible {
		Args.push("--incompatible".to_string());
	}

	if Resolved.Cargo.IgnoreRustVersion {
		Args.push("--ignore-rust-version".to_string());
	}

	// `cargo upgrade` takes one pair per crate: the comma form is
	// silently ignored.
	for Name in &Resolved.Cargo.Reject {
		Args.push("--exclude".to_string());

		Args.push(Name.clone());
	}

	Action::Enum::Command {
		Label:format!("cargo {}", Args.join(" ")),

		Args,

		CWD:Target.Directory.clone(),

		Ecosystem:Kind::Enum::Cargo,

		Program:"cargo".to_string(),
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
