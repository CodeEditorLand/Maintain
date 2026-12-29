//! # Update::Planning::Plan::Run::Build::Util::Of: Every manifest of one ecosystem, in discovery order.

/// Every manifest of one ecosystem, in discovery order.
pub(crate) fn Fn(
	Targets:&[crate::Manifest::Struct],

	Ecosystem:Kind::Enum,
) -> Vec<&crate::Manifest::Struct> {
	Targets.iter().filter(|Target| Target.Kind == Ecosystem).collect()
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
