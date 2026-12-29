//! # Update::Planning::Plan::Run::Build::Write::Pin: Plan the registry pin or the range expansion one entry needs.

/// Plan the registry pin or the range expansion one entry needs.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Target:&crate::Manifest::Struct,

	Entry:&Cargo::Entry::Struct,

	Version:&str,

	Versions:&BBTreeMap<String, String>,

	Rewrite:bool,

	Out:&mut Struct,
) {
	if Resolved
		.Registry
		.Chain
		.iter()
		.any(|Each| Each.as_str() == Entry.Name.as_str())
	{
		crate::Update::Planning::Plan::Run::Build::Manifest::Cargo::Governed::Fn(Resolved, Target, Entry, Version, Rewrite, Out);

		return;
	}

	if !Rewrite
		|| !Resolved.Cargo.ExpandVersions
		|| !crate::Update::Planning::Plan::Run::Build::Util::Need::Fn(Version)
	{
		return;
	}

	let Locked = M!(Take_Some_Or(Versions.get(&Entry.Name), Found, return));

	if Bare::Fn(Version).as_deref() == Some(Locked.as_str()) {
		return;
	}

	Out.Actions.push(Action::Enum::Write {
		Ecosystem:Kind::Enum::Cargo,
		Exact:false,
		File:Target.Path.clone(),
		From:Version.to_string(),
		Label:format!("{} {} -> {} (expand)", Entry.Name, Version, Locked),
		Name:Entry.Name.clone(),
		Section:Entry.Section.clone(),
		To:Locked.clone(),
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
