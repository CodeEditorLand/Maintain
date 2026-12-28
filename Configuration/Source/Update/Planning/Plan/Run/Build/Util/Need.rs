//! # Update::Planning::Plan::Run::Build::Util::Need: Whether a requirement is a range the manifest never finished.

/// Whether a requirement is a range the manifest never finished.
pub(crate) fn Fn(Version:&str) -> bool {

	!["=", "<", ">", "^", "~", "*"]
		.iter()
		.any(|Prefix| Version.starts_with(Prefix))

		&& Version.split('.').count() < 3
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
