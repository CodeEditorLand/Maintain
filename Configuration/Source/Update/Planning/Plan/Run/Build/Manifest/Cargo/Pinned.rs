//! # Update::Planning::Plan::Run::Build::Manifest::Cargo::Pinned: Plan only the writes Land performs itself, and refuse under `outdated`.

/// Plan only the writes Land performs itself, and refuse under `outdated`.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Targets:&[crate::Manifest::Struct],

	Ecosystem:Option<Kind::Enum>,

	LandRoot:&Path,

	mut Out:Struct,
) -> Type<Struct> {
	if Resolved.Mode == Mode::Enum::Outdated {
		return Err(Enum::Refused(
			"pin: mode outdated writes nothing - the committed tree wins"
				.to_string(),
		));
	}

	crate::Update::Planning::Plan::Run::Build::Write::CargoSide::Fn(
		Resolved,
		Targets,
		&Lock::Fn(LandRoot)?,
		Ecosystem,
		true,
		&mut Out,
	);

	Out.Summary = "pin: write the registry pins and expand the unfinished \
	               ranges"
		.to_string();

	Ok(Out)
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
