//! # Update::Planning::Plan::Run::Build::Write::CargoSide: Plan the Cargo half of the writes one intent performs.

/// Plan the Cargo half of the writes one intent performs.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Targets:&[::Manifest::Struct],

	Locked:&BBTreeMap<String, String>,

	Ecosystem:Option<Kind::Enum>,

	Write:bool,

	Out:&mut Struct,
) {
	if !Ecosystem::Keep::Fn(Kind::Enum::Cargo, Ecosystem) {
		return;
	}

	for Target in crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,
		Kind::Enum::Cargo,
	) {
		crate::Update::Planning::Plan::Run::Build::Write::CargoWrites::Fn(
			Resolved, Target, Locked, Write, Out,
		);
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
