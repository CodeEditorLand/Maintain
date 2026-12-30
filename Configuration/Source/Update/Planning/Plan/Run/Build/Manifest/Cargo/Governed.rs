//! # Update::Planning::Plan::Run::Build::Manifest::Cargo::Governed: Plan the pin a chained dependency takes from the policy.

/// Plan the pin a chained dependency takes from the policy.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Target:&::Manifest::Struct,

	Entry:&Cargo::Entry::Struct,

	Version:&str,

	Rewrite:bool,

	Out:&mut Struct,
) {
	let Latest = M!(Take_Some_Or(
		Resolved.Registry.EffectiveLatest.get(&Entry.Name),
		Found,
		{
			Out.Notes.push(Note::Struct {
				Text:format!(
					"{}: chain dependency with no effectiveLatest - manifest \
					 value stands",
					Entry.Name
				),
			});

			return;
		}
	));

	if Bare::Fn(Version).as_deref() == Some(Latest.as_str()) {
		return;
	}

	let Exact = Resolved.Cargo.PinStyle == "exact";

	let To = format!(
		"{}{}",
		(match Exact {
			true => "=",

			false => "",
		}),
		Latest
	);

	if Rewrite {
		Out.Actions.push(Action::Enum::Write {
			Ecosystem:Kind::Enum::Cargo,
			Exact,
			File:Target.Path.clone(),
			From:Version.to_string(),
			Label:format!("{} {} -> {} (registry)", Entry.Name, Version, To),
			Name:Entry.Name.clone(),
			Section:Entry.Section.clone(),
			To:Latest.clone(),
		});

		return;
	}

	Out.Notes.push(Note::Struct {
		Text:format!(
			"{} {} -> {} pending (update pin)",
			Entry.Name, Version, To
		),
	});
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
