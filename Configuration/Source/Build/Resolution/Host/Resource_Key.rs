//! # Build::Resolution::Host::Resource_Key: The Tauri resource key of a repo-relative source address (relative to

/// The Tauri resource key of a repo-relative source address (relative to
/// `Element/Mountain`, where `tauri.conf.json` lives).
pub fn Fn(From:&str) -> String {
	match From.strip_prefix("Element/Mountain/") {
		Some(Rest) => Rest.to_string(),

		None => {
			match From.strip_prefix("Element/") {
				Some(Rest) => format!("../{Rest}"),

				None => From.to_string(),
			}
		},
	}
}

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::{Enum, Result::Type};
use crate::{
	Build::Resolution::Host::{
		Needed::Fn as Needed,
		Resolution::Struct as Resolution,
		Resolve::Fn as Resolve,
		Server_Entry::Fn as Server_Entry,
		Workbench_Route::Fn as Workbench_Route,
	},
};
use self::Fn as Resource_Key;
