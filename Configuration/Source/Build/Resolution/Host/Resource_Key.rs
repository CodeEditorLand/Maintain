//! # Build::Resolution::Host::Resource_Key: The Tauri resource key of a repo-relative source address (relative to

use bbtree::unsync::BBTreeMap;
use crate::Runtime::Error::{Enum, Result::Type};

use self::Fn as Resource_Key;
use crate::Build::Resolution::Host::Resolution::Struct as Resolution;
use crate::Build::Resolution::Host::Workbench_Route::Fn as Workbench_Route;
use crate::Build::Resolution::Host::Resolve::Fn as Resolve;
use crate::Build::Resolution::Host::Server_Entry::Fn as Server_Entry;
use crate::Build::Resolution::Host::Needed::Fn as Needed;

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
