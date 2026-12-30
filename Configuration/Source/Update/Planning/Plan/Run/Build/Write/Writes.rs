//! # Update::Planning::Plan::Run::Build::Write::Writes: Plan every write Land performs itself.

/// Plan every write Land performs itself.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Locked:&BBTreeMap<String, String>,

	Ecosystem:Option<Kind::Enum>,

	Out:&mut Struct,
) {
	let Rewrite = Resolved.Mode == Mode::Enum::Latest;

	crate::Update::Planning::Plan::Run::Build::Write::CargoSide::Fn(
		Resolved, Targets, Locked, Ecosystem, Rewrite, Out,
	);

	if !Ecosystem::Keep::Fn(Kind::Enum::NPM, Ecosystem) {
		return;
	}

	if !Rewrite {
		Out.Notes.push(Note::Struct {
			Text:concat!(
				"mode defined: npm is untouched - ",
				"`--mode latest` is the only path to a rewrite"
			)
			.to_string(),
		});

		return;
	}

	for Target in crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,
		Kind::Enum::NPM,
	) {
		crate::Update::Planning::Plan::Run::Build::Manifest::Ecosystem::NPMWrites::Fn(Resolved, Target, Out);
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
