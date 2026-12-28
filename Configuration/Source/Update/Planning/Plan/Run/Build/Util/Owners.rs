//! # Update::Planning::Plan::Run::Build::Util::Owners: Every Cargo manifest that owns a workspace, in discovery order.

/// Every Cargo manifest that owns a workspace, in discovery order.
pub(crate) fn Fn(
	Targets:&[crate::Manifest::Struct],
) -> Vec<&crate::Manifest::Struct> {

	crate::Update::Planning::Plan::Run::Build::Util::Of::Fn(
		Targets,

		Kind::Enum::Cargo,
	)
	.into_iter()
	.filter(|Target| Workspace::Fn(&Target.Path))
	.collect()
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::{
	Manifest::{Bare, Cargo, Kind, Lock, NPM},
	Policy::Mode,
	Runtime::Error::{Enum, Result::Type},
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
