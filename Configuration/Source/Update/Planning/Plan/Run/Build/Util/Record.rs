//! # Update::Planning::Plan::Run::Build::Util::Record: Record the refusal a write raises, if any, and report whether it did.

/// Record the refusal a write raises, if any, and report whether it did.
pub(crate) fn Fn(
	Resolved:&crate::Policy::Struct,

	Target:&::Manifest::Struct,

	Name:&str,

	Parsed:bool,

	Out:&mut Struct,
) -> bool {
	match Refuse::Fn(Resolved, Target, Name, Parsed) {
		Some(Refusal) => {
			Out.Refusals.push(Refusal);

			true
		},

		None => false,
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
