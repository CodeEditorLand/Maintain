//! # Update::Planning::Plan::Run::Build::Manifest::Ecosystem::NPMWrites: Plan every write one `package.json` needs.

/// Plan every write one `package.json` needs.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Target:&crate::Manifest::Struct,

	Out:&mut Struct,
) {
	let Package = match NPM::Fn(&Target.Path) {
		Ok(Some(Package)) => Some(Package),

		_ => None,
	};

	if crate::Update::Planning::Plan::Run::Build::Util::Record::Fn(
		Resolved,
		Target,
		"*",
		Package.is_some(),
		Out,
	) {
		return;
	}

	let Package = M!(Let_Some(Package, Package, {
		return;
	}));

	// `ncu` writes the versions it resolves, so the only decision left
	// here is which packages the policy refuses to let it move.
	for Entry in NPM::Entry::List::Fn(&Package) {
		crate::Update::Planning::Plan::Run::Build::Util::Record::Fn(
			Resolved,
			Target,
			&Entry.Name,
			true,
			Out,
		);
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
